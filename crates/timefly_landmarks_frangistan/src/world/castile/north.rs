//! The green side, where it rains, and everybody's walking to the same place with a stick.
use super::*;

/// Santiago. You walk for a month and then you bang your head on a statue, for cleverness. It's what you do.
pub(super) fn santiago(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [184, 176, 154];
    let y = 0.66;
    s.block([172, 166, 154], [-6., 0., 170., 116.], 0., 0.64);
    let bare = phase == "new";
    // The front's at -x, looking at the square.
    s.block(c, [0., 0., 86., 11.], 0., 22.);
    s.ridged(TILE, [0., 0., 86.6, 12.], 22., 3.4);
    s.block(c, [20., 0., 12., 66.], 0., 22.);
    s.placed(Vec2::new(20., 0.), 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 66.6, 13.], 22., 3.4)
    });
    for e in [-1., 1.] {
        s.block(c, [0., 8.4 * e, 86., 6.], 0., 15.);
        s.taper(GRANITE, [0., 8.4 * e, 86.4, 6.6], 15., 17., [86.4, 0.5]);
        for x in along(78., s.steps(10, 8, 5)) {
            if (x - 20.).abs() > 8. {
                s.light(
                    DARK,
                    Vec3::new(x, 5., 11.44 * e),
                    Vec2::Y * e,
                    [1.7, 5.4],
                    true,
                );
                s.block(c, [x + 3.9, 11.8 * e, 1.2, 1.4], 0., 16.4);
            }
        }
        for z in [2.4, -2.4] {
            s.light(
                OAK,
                Vec3::new(20. + z, y, 33.04 * e),
                Vec2::Y * e,
                [2.8, 5.4],
                true,
            );
            s.light(
                DARK,
                Vec3::new(20. + z, 11., 33.04 * e),
                Vec2::Y * e,
                [2.4, 5.6],
                true,
            );
        }
    }
    s.post(
        c,
        Vec2::new(43., 0.),
        &[
            (13., 0.),
            (13., 11.),
            (12., 12.6),
            (6., 13.),
            (6., 22.),
            (0., 25.),
        ],
        s.steps(16, 12, 8),
    );
    for i in 0..5 {
        let v = Vec2::from_angle(-1.2 + 0.6 * i as f32);
        s.post(
            c,
            Vec2::new(43., 0.) + 13. * v,
            &[(3.2, 0.), (3.2, 9.), (0., 12.)],
            9,
        );
    }
    s.post(c, Vec2::new(20., 0.), &[(6.6, 22.), (6.6, 31.)], 8);
    dome(s, GRANITE, Vec2::new(20., 0.), 6.4, 31., 5.4);
    s.post(
        c,
        Vec2::new(20., 0.),
        &[(1.3, 36.), (1.3, 39.), (0., 41.)],
        8,
    );
    if bare {
        // The old front: two plain towers, and a door with two hundred stone people round it, tuning up.
        for e in [-1., 1.] {
            s.block(c, [-47., 12. * e, 9., 9.], 0., 33.);
            s.taper(TILE, [-47., 12. * e, 9.8, 9.8], 33., 37., [0.2, 0.2]);
            for h in [18., 26.] {
                s.light(
                    DARK,
                    Vec3::new(-51.54, h, 12. * e),
                    Vec2::NEG_X,
                    [2.4, 4.6],
                    true,
                );
            }
        }
        s.block(c, [-47., 0., 8., 15.], 0., 23.);
        for (z, w) in [(-5., 3.), (0., 5.), (5., 3.)] {
            s.light(
                DARK,
                Vec3::new(-51.04, y, z),
                Vec2::NEG_X,
                [w, 1.6 * w],
                true,
            );
        }
        s.medal([82, 92, 132], Vec3::new(-51.06, 15., 0.), Vec2::NEG_X, 3.);
    } else {
        // The gold-coloured front that they put over the front, to keep the rain off the front.
        let g: Colour = [198, 184, 148];
        for e in [-1., 1.] {
            let p = Vec2::new(-49., 13. * e);
            s.block(g, [p.x, p.y, 11., 11.], 0., 40.);
            for h in [9., 20., 31.] {
                s.light(
                    DARK,
                    point(p + Vec2::new(-5.54, 0.), h),
                    Vec2::NEG_X,
                    [2.8, 5.6],
                    true,
                );
                s.block(WHITE, [p.x, p.y, 12., 12.], h - 2.4, h - 1.6);
            }
            for (half, lo, hi) in [(4.6, 40., 52.), (3.6, 52., 60.), (2.5, 60., 66.)] {
                s.block(g, [p.x, p.y, 2. * half, 2. * half], lo, hi);
                s.block(
                    WHITE,
                    [p.x, p.y, 2. * half + 1., 2. * half + 1.],
                    hi - 0.6,
                    hi + 0.2,
                );
                for v in SIDES {
                    s.light(
                        DARK,
                        point(p + (half + 0.03) * v, lo + 1.8),
                        v,
                        [0.7 * half, 0.6 * (hi - lo)],
                        true,
                    );
                    let q = p + half * (v + v.perp());
                    s.post(g, q, &[(0.7, hi), (0.9, hi + 1.2), (0., hi + 3.)], 6);
                }
            }
            dome(s, g, p, 2.3, 66.2, 3.);
            s.post(g, p, &[(0.8, 69.), (0.8, 71.), (0.3, 72.), (0., 75.)], 8);
        }
        s.block(g, [-49., 0., 10., 15.5], 0., 30.);
        for (h, w, tall) in [(8., 4.6, 7.6), (18., 5.4, 9.4)] {
            s.light(
                [72, 92, 126],
                Vec3::new(-54.05, h, 0.),
                Vec2::NEG_X,
                [w, tall],
                true,
            );
        }
        s.block(g, [-49., 0., 8., 11.], 30., 36.);
        s.block(g, [-49., 0., 7., 6.], 36., 42.);
        // That's him at the top, dressed for the walk. Hat, stick. He's got no umbrella, and he's in Galicia.
        s.post(
            WHITE,
            Vec2::new(-52.4, 0.),
            &[
                (0.7, 36.),
                (0.5, 38.4),
                (0.36, 39.),
                (0.4, 39.6),
                (0., 40.1),
            ],
            8,
        );
        for z in [-7.6, -3.4, 3.4, 7.6] {
            s.post(
                WHITE,
                Vec2::new(-54.6, z),
                &[(0.7, 7.), (0.6, 28.4), (0.9, 29.2)],
                8,
            );
        }
        for e in [-1., 1.] {
            climb(s, g, [-60., 6. * e, 5., 11.], [y, 6.4], Vec2::X, 10);
        }
        s.block(g, [-56., 0., 4., 24.], 0., 6.6);
        s.light(DARK, Vec3::new(-58.04, y, 0.), Vec2::NEG_X, [3., 4.4], true);
        // The clock tower. The bell goes for miles, and it's only got one hand. It's got no minutes. You've walked a month.
        let p = Vec2::new(34., 21.);
        s.block(c, [p.x, p.y, 13., 13.], 0., 40.);
        s.medal(WHITE, Vec3::new(p.x, 34., p.y + 6.55), Vec2::Y, 2.6);
        s.beam(
            DARK,
            Vec3::new(p.x, 34., p.y + 6.7),
            Vec3::new(p.x + 0.8, 35.8, p.y + 6.7),
            0.12,
        );
        s.block(WHITE, [p.x, p.y, 14., 14.], 39.4, 40.2);
        for (r, lo, hi) in [(5.2, 40., 52.), (3.6, 52., 61.)] {
            s.post(
                c,
                p,
                &[(r, lo), (r, hi), (r + 0.5, hi), (r + 0.5, hi + 0.7)],
                8,
            );
            for v in SIDES {
                s.light(
                    DARK,
                    point(p + 0.95 * r * v, lo + 2.),
                    v,
                    [0.6 * r, 0.6 * (hi - lo)],
                    true,
                );
            }
        }
        dome(s, c, p, 3.5, 61.6, 4.4);
        s.post(c, p, &[(1., 65.6), (1., 69.), (0.3, 70.), (0., 74.)], 8);
    }
    s.block(GRANITE, [4., 34., 40., 5.], 0., 13.);
    s.block(GRANITE, [4., -34., 40., 5.], 0., 13.);
    for z in [34., -34.] {
        glaze(
            s,
            Some(WHITE),
            [4., z, 40., 5.],
            &[1.6, 7.6],
            [1.4, 2.8, 5.],
        );
        s.ridged(TILE, [4., z, 40.6, 5.8], 13., 1.7);
    }
    for i in 0..if bare { 7 } else { 14 } {
        let p = Vec2::new(-64. - 22. * odd(i), -36. + 72. * odd(i + 21));
        folk(s, &[(p.x, p.y)], y);
        if s.near() {
            // Sticks. A shell on a string.
            s.rod(
                OAK,
                Vec3::new(p.x + 0.4, y, p.y),
                Vec3::new(p.x + 0.46, y + 1.7, p.y),
                0.03,
            );
        }
    }
    folk(s, &[(-80., 4.), (-81., 6.), (-79., 7.)], y - 0.3);
}

/// Puente la Reina. Two roads of walkers get to one river, so a queen bought a bridge.
pub(super) fn reina(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [212, 188, 146];
    // Along x, six arches you can see and one you can't. Zero's at the water.
    let deck = |x: f32| 5.6 + 3.8 * (1. - (x / 60.).powi(2)).max(0.);
    let arches = [
        (-43.4f32, 6f32),
        (-28., 7.),
        (-9.4, 9.2),
        (10.4, 8.6),
        (28., 6.8),
        (43., 6.),
    ];
    let mut from = -60.;
    for (i, (x, r)) in arches.into_iter().enumerate() {
        let [lo, hi] = [x - r, x + r];
        s.block(
            c,
            [0.5 * (from + lo), 0., lo - from, 4.4],
            -1.5,
            deck(0.5 * (from + lo)) - 0.4,
        );
        s.arch_bay(
            c,
            [x, 0., 2. * r, 4.4],
            0.4,
            (r * 0.86).min(deck(x) - 2.),
            deck(x) - 0.4,
        );
        if i > 0 {
            // A little arch over each leg, for when there's too much river.
            let m = 0.5 * (from + lo);
            for e in [-1., 1.] {
                s.light(
                    DARK,
                    Vec3::new(m, 3., 2.22 * e),
                    Vec2::Y * e,
                    [1.5, 3.2],
                    true,
                );
                s.polygon(
                    c,
                    &[
                        Vec2::new(m - 1.6, 2.2 * e),
                        Vec2::new(m, 4.6 * e),
                        Vec2::new(m + 1.6, 2.2 * e),
                    ],
                    -1.5,
                    2.6,
                );
            }
        }
        from = hi;
    }
    s.block(
        c,
        [0.5 * (from + 60.), 0., 60. - from, 4.4],
        -1.5,
        deck(0.5 * (from + 60.)) - 0.4,
    );
    let n = s.steps(24, 14, 8);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| -60. + 120. * k as f32 / n as f32);
        s.girder(
            FLAGS,
            4.4,
            Vec3::new(a, deck(a), 0.),
            Vec3::new(b, deck(b), 0.),
            [deck(a) - 0.9, deck(b) - 0.9],
        );
        for e in [-1., 1.] {
            s.girder(
                c,
                0.4,
                Vec3::new(a, deck(a) + 1., 2. * e),
                Vec3::new(b, deck(b) + 1., 2. * e),
                [deck(a) - 0.6, deck(b) - 0.6],
            );
        }
    }
    for x in [-1., 1.] {
        s.block([176, 164, 138], [70. * x, 0., 20.4, 18.], -2., 5.4);
    }
    if matches!(phase, "tower" | "bird") {
        // Three towers. The Virgin was in the middle one, and a bird came with a bit of water in its beak and did her face.
        for (x, h) in [(-59., 15.), (0.5, 17.), (59., 15.)] {
            let lo = deck(x) - 0.4;
            for e in [-1., 1.] {
                s.block(c, [x, 2.4 * e, 5., 1.2], lo, h);
            }
            s.block(c, [x, 0., 5., 6.], lo + 3.4, h);
            s.taper(TILE, [x, 0., 5.8, 6.8], h, h + 2.6, [0.3, 0.3]);
            s.light(
                DARK,
                Vec3::new(x, lo + 4.6, 3.03),
                Vec2::Y,
                [1.1, 1.8],
                true,
            );
        }
        s.post(
            [72, 92, 152],
            Vec2::new(0.5, 3.1),
            &[(0.36, 14.), (0.24, 15.), (0.2, 15.4), (0., 15.8)],
            7,
        );
    }
    if phase == "bird" {
        let p = Vec3::new(1.4, 15.2, 4.3);
        s.boulder([92, 76, 62], Vec2::new(p.x, p.z), p.y, 0.22);
        for e in [-1., 1.] {
            s.beam([72, 62, 54], p, p + Vec3::new(0.5 * e, 0.34, 0.3), 0.06);
        }
        // Everybody rang the bells, and the general got cross. It's a bird, he said.
        folk(
            s,
            &[
                (66., 4.),
                (67., 3.),
                (68., 5.),
                (69., 3.4),
                (70., 5.6),
                (71., 4.),
                (72., 2.4),
                (66., -4.),
                (68., -3.),
                (-67., 3.),
                (-68., 4.4),
            ],
            5.42,
        );
    }
    for (x, k) in [(-30., 0.), (-14., 1.), (2., 2.), (22., 3.), (34., 4.)] {
        folk(s, &[(x, 0.9 * (k as f32).sin())], deck(x) + 0.02);
        if s.near() {
            s.rod(
                OAK,
                Vec3::new(x + 0.5, deck(x), 0.9),
                Vec3::new(x + 0.56, deck(x) + 1.7, 0.9),
                0.03,
            );
        }
    }
    for i in 0..8 {
        let e = if i % 2 == 0 { 1. } else { -1. };
        tree(
            s,
            Vec2::new(
                e * (64. + 12. * odd(i)),
                if i % 3 == 0 { 7.4 } else { -7.4 },
            ),
            13. + 5. * odd(i + 4),
            i,
        );
    }
}

/// Santa María del Naranco. A king's front room up a hill, and then it was a church, because the church fell down.
pub(super) fn naranco(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [206, 184, 142];
    let y = 0.66;
    s.block(TURF, [0., 0., 64., 52.], 0., 0.63);
    s.block([186, 176, 152], [0., 9., 10., 12.], 0., y);
    let hi = 9.4;
    // 20 long and 6 across, two floors, and no wood in it at all. Not a stick. It said so in a book.
    s.block(c, [0., 0., 14.6, 6.4], 0., hi);
    for x in [-1., 1.] {
        s.block(c, [8.7 * x, 0., 2.9, 6.4], 0., 4.2);
        s.block(c, [8.7 * x, 0., 2.9, 6.4], 7.6, hi);
        for z in [-2.6, -0.95, 0.95, 2.6] {
            s.post(
                WHITE,
                Vec2::new(9.8 * x, z),
                &[(0.24, 4.2), (0.2, 6.6), (0.36, 7.), (0.36, 7.6)],
                s.steps(9, 7, 5),
            );
            if s.near() {
                s.post(
                    tone(WHITE, -20),
                    Vec2::new(9.8 * x, z),
                    &[(0.26, 5.), (0.26, 5.2)],
                    8,
                );
                s.post(
                    tone(WHITE, -20),
                    Vec2::new(9.8 * x, z),
                    &[(0.25, 5.8), (0.25, 6.)],
                    8,
                );
            }
        }
        for z in [-2.7, 2.7] {
            s.block(c, [8.7 * x, z, 2.9, 1.], 4.2, 7.7);
        }
        s.light(
            DARK,
            Vec3::new(10.18 * x, y, 0.),
            Vec2::X * x,
            [2., 2.8],
            true,
        );
        for (z, w) in [(-0.8, 0.6), (0., 0.7), (0.8, 0.6)] {
            s.light(
                DARK,
                Vec3::new(10.18 * x, 8., z),
                Vec2::X * x,
                [w, 1.1],
                true,
            );
        }
    }
    s.gabled(TILE, [0., 0., 20.8, 7.2], [hi, hi + 2.]);
    for x in along(17., 7) {
        for e in [-1., 1.] {
            if x.abs() > 1.9 || e < 0. {
                s.block(tone(c, 8), [x, 3.5 * e, 0.8, 0.8], 0., hi - 0.5);
            }
        }
    }
    for x in [-5., 5.] {
        for e in [-1., 1.] {
            s.light(
                DARK,
                Vec3::new(x, 1.4, 3.23 * e),
                Vec2::Y * e,
                [0.6, 1.3],
                true,
            );
        }
    }
    // Two lots of stairs to one door, in case you meet somebody.
    s.block(c, [0., 5., 4., 3.4], 0., 4.1);
    for e in [-1., 1.] {
        climb(s, c, [5.2 * e, 5.1, 3., 6.4], [y, 4.1], Vec2::X * -e, 14);
    }
    s.light(OAK, Vec3::new(0., 4.1, 3.24), Vec2::Y, [1.4, 2.6], true);
    s.gabled(TILE, [0., 5., 4.6, 4.], [7.2, 8.2]);
    for (x, z) in [(-1.7, 6.4), (1.7, 6.4)] {
        s.block(c, [x, z, 0.5, 0.5], 4.1, 7.2);
    }
    if phase == "church" {
        // They put a bell on it, and a priest in it, and he bricked up the good end for his kitchen.
        s.block(tone(c, -14), [12.6, 0.4, 6., 7.], 0., 6.);
        s.gabled(TILE, [12.6, 0.4, 6.8, 7.8], [6., 7.6]);
        s.square_pane(DARK, Vec3::new(15.63, 2.6, 0.4), Vec2::X, [1., 1.2]);
        s.block(c, [-6., 0., 0.7, 2.4], hi + 1.2, hi + 3.6);
        s.post(
            COPPER,
            Vec2::new(-6.6, 0.),
            &[(0.36, hi + 2.2), (0.2, hi + 3.)],
            8,
        );
        for i in 0..5 {
            s.block(
                [92, 72, 56],
                [16. + 2.2 * i as f32, 12., 1.2, 0.8],
                0.,
                y + 0.9,
            );
        }
    }
    for (i, (x, z)) in [
        (-26., -18.),
        (-16., -22.),
        (4., -22.),
        (18., -20.),
        (28., -10.),
        (-28., 4.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + 4. * odd(i), i);
    }
    let crowd: &[(f32, f32)] = if phase == "palace" {
        &[(-2., 14.), (-1., 15.), (4., 13.), (8., 16.), (-12., 10.)]
    } else {
        &[(-4., 15.), (-3., 16.), (14., -8.)]
    };
    folk(s, crowd, y);
    folk(s, &[(9.4, 1.7), (9.3, -0.2)], 4.22);
}

/// The Tower of Hercules. The Romans' one's still in there. They gave it a coat, seventeen hundred years after.
pub(super) fn hercules(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [198, 184, 154];
    // A bald hill with the sea round three sides. You go up to it, and it gets bigger, and then it's just big.
    let n = s.steps(26, 18, 11);
    let ring = |r: f32, k: usize| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                r * (0.95 + 0.08 * odd(i + 30 * k))
                    * Vec2::from_angle(-TAU * (i as f32 + 0.3) / n as f32)
            })
            .collect()
    };
    for k in 0..7 {
        let col = if k < 2 {
            [142, 132, 118]
        } else {
            tone([126, 152, 88], 4 * (k % 3) as i32 - 4)
        };
        s.polygon(
            col,
            &ring(118. - 13. * k as f32, k),
            0.,
            1.6 * (k as f32 + 1.),
        );
    }
    let y = 11.2;
    s.block(FLAGS, [0., 0., 34., 34.], 9., y);
    s.block(c, [0., 0., 32., 32.], y, y + 2.4);
    let base = y + 2.4;
    let old = matches!(phase, "roman" | "shell");
    let (half, top) = (5.6, base + 34.);
    if phase == "roman" {
        // There was a ramp all the way round the outside, so an ox could take the firewood up. Then it had to come down backwards.
        s.block(tone(c, 6), [0., 0., 2. * half, 2. * half], base, top);
        let turns = 6;
        for i in 0..4 * turns {
            let out = SIDES[i % 4];
            let along = -out.perp();
            let lo = base + (top - base - 2.) * i as f32 / (4 * turns) as f32;
            let hi = base + (top - base - 2.) * (i as f32 + 1.) / (4 * turns) as f32;
            let p = (half + 1.4) * out;
            for k in 0..4 {
                let q = p + (half + 1.4) * (0.5 * k as f32 - 0.75) * along;
                let size = out.abs() * 2.8 + along.abs() * 0.5 * (half + 1.4);
                let y = lo + (hi - lo) * (k as f32 + 1.) / 4.;
                s.block(c, [q.x, q.y, size.x, size.y], y - 1.3, y);
            }
            s.block(
                c,
                [
                    p.x + 1.1 * out.x + (half + 1.) * along.x,
                    p.y + 1.1 * out.y + (half + 1.) * along.y,
                    0.9,
                    0.9,
                ],
                base,
                hi + 1.,
            );
        }
        s.post(
            c,
            Vec2::ZERO,
            &[(4., top), (4., top + 5.), (4.5, top + 5.), (4.5, top + 5.6)],
            14,
        );
        s.post(
            [232, 132, 52],
            Vec2::ZERO,
            &[(1.7, top + 5.6), (1.2, top + 7.4), (0., top + 9.6)],
            7,
        );
        s.post(
            [246, 206, 92],
            Vec2::new(0.2, 0.),
            &[(1., top + 5.8), (0.6, top + 8.), (0., top + 10.2)],
            6,
        );
        folk(s, &[(9., -22.), (10., -23.), (-14., 20.)], y);
    } else if phase == "shell" {
        // Then everybody took the ramp home to make a house out of. You can see the line where it went.
        s.block(tone(c, -8), [0., 0., 2. * half, 2. * half], base, top - 3.);
        s.broken(tone(c, -8), [0., 0., 2. * half, 2. * half], top - 3., 1.8);
        for i in 0..24 {
            let out = SIDES[i % 4];
            let along = -out.perp();
            let [lo, hi] = [i, i + 1].map(|k| base + (top - base - 6.) * k as f32 / 24.);
            s.beam(
                tone(c, -30),
                point(1.005 * half * out - half * along, lo),
                point(1.005 * half * out + half * along, hi),
                0.24,
            );
        }
        for i in 0..18 {
            let a = Vec2::from_angle(2.4 * i as f32) * (9. + 6. * odd(i));
            s.boulder(c, a, base, 0.5 + 0.7 * odd(i + 5));
        }
        folk(s, &[(12., 21.), (13., 22.)], y);
    }
    if !old {
        s.block(c, [0., 0., 2. * half, 2. * half], base, top);
        // The coat's got a stripe on it, going up and round, to say where the ramp was.
        for i in 0..20 {
            let out = SIDES[i % 4];
            let along = -out.perp();
            let [lo, hi] = [i, i + 1].map(|k| base + 1. + (top - base - 3.) * k as f32 / 20.);
            s.beam(
                tone(c, 22),
                point(half * out - half * along, lo),
                point(half * out + half * along, hi),
                0.36,
            );
        }
        for out in SIDES {
            for (k, t) in [(0, -2.2), (1, 1.8), (2, -1.4), (3, 2.2), (4, -2.)] {
                s.square_pane(
                    DARK,
                    point(
                        (half + 0.04) * out + t * out.perp(),
                        base + 5. + 6. * k as f32,
                    ),
                    out,
                    [1., 1.7],
                );
            }
            s.block(
                c,
                [
                    (half - 0.4) * (out.x - out.y),
                    (half - 0.4) * (out.y + out.x),
                    1.4,
                    1.4,
                ],
                base,
                top + 0.6,
            );
        }
        s.block(
            tone(c, 12),
            [0., 0., 2. * half + 1.2, 2. * half + 1.2],
            top - 0.4,
            top + 0.6,
        );
        s.post(
            c,
            Vec2::ZERO,
            &[
                (4.4, top),
                (4.4, top + 7.),
                (4.9, top + 7.),
                (4.9, top + 7.8),
                (2.9, top + 7.8),
                (2.9, top + 12.6),
                (3.3, top + 12.6),
                (3.3, top + 13.2),
            ],
            8,
        );
        s.post(
            [206, 226, 232],
            Vec2::ZERO,
            &[(1.7, top + 13.2), (1.7, top + 16.)],
            10,
        );
        s.post(
            COPPER,
            Vec2::ZERO,
            &[(1.9, top + 16.), (0.9, top + 17.6), (0., top + 18.6)],
            10,
        );
        // Hercules buried a giant's head under it. Then he had some lunch.
        s.medal(WHITE, Vec3::new(44., 6.6, 60.), Vec2::Y, 0.8);
        folk(
            s,
            &[(9., 24.), (10., 25.), (-6., 26.), (22., -3.), (24., -4.)],
            y,
        );
    }
    s.girder(
        [206, 196, 172],
        4.,
        Vec3::new(0., y + 0.04, 17.),
        Vec3::new(4., 1.7, 104.),
        [8., 0.],
    );
}

/// Suso, San Millán's place. He was a hermit, and it went so well there were soon two hundred of him.
pub(super) fn suso(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [176, 126, 92];
    let c: Colour = [196, 166, 128];
    let y = 0.66;
    s.block([176, 156, 118], [0., 12., 66., 30.], 0., 0.64);
    // The cliff's behind, at -z, with holes in. That's where they lived. One each.
    for k in 0..5 {
        let n = s.steps(14, 10, 6);
        let f = k as f32;
        let line: Vec<Vec2> = (0..=n)
            .map(|i| {
                Vec2::new(
                    -36. + 72. * i as f32 / n as f32,
                    -5. - 2.6 * f + 1.8 * odd(i + 20 * k),
                )
            })
            .collect();
        for w in line.windows(2) {
            s.polygon(
                tone(
                    if k == 4 { [112, 132, 76] } else { rock },
                    5 * (k as i32 % 2),
                ),
                &[Vec2::new(w[0].x, -34.), w[0], w[1], Vec2::new(w[1].x, -34.)]
                    .map(|p| Vec2::new(p.x, p.y)),
                0.,
                3.4 * (f + 1.),
            );
        }
    }
    let caves = [(-28., 1.), (-21., 1.4), (22., 1.), (29., 1.6), (-32., 5.)];
    for (x, h) in caves {
        s.light(
            DARK,
            Vec3::new(x, h, if h > 3. { -5.4 } else { -2.9 }),
            Vec2::Y,
            [1.9, 2.6],
            true,
        );
    }
    if phase == "hermit" {
        for (x, h) in [(-12., 1.), (-5., 1.2), (3., 1.), (11., 1.5)] {
            s.light(DARK, Vec3::new(x, h, -2.9), Vec2::Y, [2., 2.7], true);
        }
        folk(s, &[(3., 2.)], y);
        folk(s, &[(-14., 16.), (-13., 17.), (-12., 16.4), (-10., 17.)], y);
        s.post(
            [232, 132, 52],
            Vec2::new(5., 3.),
            &[(0.4, y), (0.24, y + 0.6), (0., y + 1.)],
            6,
        );
        return;
    }
    // Two naves, one behind another, up against the holes. The arches are horseshoes: the masons were from the south.
    s.block(c, [0., 0.6, 26., 11.], 0., 6.8);
    s.gabled(TILE, [0., 0.6, 26.8, 11.8], [6.8, 9.]);
    s.block(c, [10., 0.6, 9., 9.4], 0., 10.4);
    s.taper(TILE, [10., 0.6, 9.8, 10.2], 10.4, 12.6, [0.4, 0.4]);
    for x in [-9., -4., 1.] {
        s.light(DARK, Vec3::new(x, 3.2, 6.13), Vec2::Y, [0.7, 1.7], true);
    }
    // A porch, with seven princes in boxes. They've got no heads. The heads are somewhere else. There was a disagreement.
    let porch = 9.4;
    s.taper(
        TILE,
        [-1., 0.5 * (6. + porch) + 0.2, 23., porch - 5.6],
        4.2,
        5.6,
        [23., 0.4],
    );
    for x in along(22., 6) {
        s.post(
            WHITE,
            Vec2::new(-1. + x, porch - 0.4),
            &[(0.26, y), (0.22, 3.), (0.4, 3.4), (0.4, 4.3)],
            8,
        );
    }
    for i in 0..7 {
        s.block(
            [176, 168, 152],
            [-10. + 2.6 * i as f32, 7., 0.9, 1.9],
            0.,
            y + 0.8,
        );
    }
    s.light(OAK, Vec3::new(9., y, 6.13), Vec2::Y, [1.6, 2.9], true);
    s.block(
        c,
        [-15., 1., 5., 5.],
        0.,
        if phase == "words" { 9. } else { 12. },
    );
    s.taper(
        TILE,
        [-15., 1., 5.8, 5.8],
        if phase == "words" { 9. } else { 12. },
        if phase == "words" { 10.8 } else { 13.8 },
        [0.3, 0.3],
    );
    s.light(
        DARK,
        Vec3::new(-15., if phase == "words" { 6.4 } else { 9.4 }, 3.53),
        Vec2::Y,
        [1.2, 1.9],
        true,
    );
    if phase == "words" {
        // He's writing in the margin. It's Latin, and he's putting what it means. That's the first Spanish there is. It's homework.
        s.block(OAK, [15.6, 9., 1.4, 0.9], y + 0.9, y + 1.1);
        for (x, z) in [(15., 8.7), (16.2, 8.7), (15., 9.3), (16.2, 9.3)] {
            s.rod(OAK, Vec3::new(x, y, z), Vec3::new(x, y + 0.9, z), 0.05);
        }
        s.block(WHITE, [15.6, 9., 0.7, 0.5], y + 1.1, y + 1.18);
        folk(s, &[(15.6, 8.), (-6., 13.), (-7., 14.)], y);
    } else {
        folk(s, &[(2., 14.), (3., 15.), (5., 14.), (-12., 16.)], y);
    }
    for (i, (x, z)) in [(-26., 18.), (-30., 10.), (28., 16.), (22., 22.), (31., 6.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + 4. * odd(i), i);
    }
}

/// Sant Climent de Taüll. The tower's thin so God can get it out of the box.
pub(super) fn taull(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [168, 156, 138];
    let slab: Colour = [96, 98, 102];
    let y = 0.66;
    s.block(TURF, [0., 0., 62., 46.], 0., 0.63);
    // Three aisles, three round ends at +x, and one roof over the lot, made of black slates with moss on.
    s.block(c, [-2., 0., 21., 13.4], 0., 6.4);
    s.gabled(slab, [-2., 0., 22., 14.6], [6.4, 10.6]);
    for (z, r, h) in [(0., 3.1, 7.6), (-4.6, 1.8, 5.2), (4.6, 1.8, 5.2)] {
        s.post(c, Vec2::new(8.5, z), &[(r, 0.), (r, h)], s.steps(16, 11, 7));
        s.post(
            slab,
            Vec2::new(8.5, z),
            &[(r + 0.3, h), (0., h + 0.5 * r + 0.3)],
            s.steps(16, 11, 7),
        );
        s.light(
            DARK,
            Vec3::new(8.5 + r - 0.02, 0.4 * h, z),
            Vec2::X,
            [0.5, 1.3],
            true,
        );
        if s.near() {
            for i in 0..9 {
                let v = Vec2::from_angle(-1.4 + 0.35 * i as f32);
                s.post(
                    tone(c, 14),
                    Vec2::new(8.5, z) + (r + 0.05) * v,
                    &[(0.1, 0.), (0.1, h - 0.4)],
                    5,
                );
            }
        }
    }
    s.light(OAK, Vec3::new(-12.54, y, 0.), Vec2::NEG_X, [1.8, 3.], true);
    s.light(
        DARK,
        Vec3::new(-12.54, 6., 0.),
        Vec2::NEG_X,
        [0.7, 1.6],
        true,
    );
    // Seven floors, and nothing on any of them.
    let p = Vec2::new(5.6, 8.9);
    let h = 3.4;
    for k in 0..7 {
        let lo = h * k as f32;
        s.block(
            tone(c, if k % 2 == 0 { 0 } else { 5 }),
            [p.x, p.y, 4.4, 4.4],
            if k == 0 { 0. } else { lo },
            lo + h,
        );
        s.block([186, 132, 102], [p.x, p.y, 4.6, 4.6], lo + h - 0.22, lo + h);
        for v in SIDES {
            let gaps: &[f32] = match k {
                0 => &[],
                1 => &[0.],
                5 => &[-1.1, 0., 1.1],
                _ => &[-0.62, 0.62],
            };
            for t in gaps {
                s.light(
                    DARK,
                    point(p + 2.23 * v + *t * v.perp(), lo + 0.7),
                    v,
                    [if k == 5 { 0.8 } else { 0.9 }, 1.9],
                    true,
                );
            }
        }
    }
    s.taper(slab, [p.x, p.y, 5.4, 5.4], 7. * h, 7. * h + 3.4, [0.1, 0.1]);
    match phase {
        "new" => {
            // It's the tenth of December, and there's a bishop. Tomorrow he's doing the one up the road.
            for i in 0..9 {
                folk(s, &[(-18. - 5. * odd(i), -4. + 8. * odd(i + 7))], y);
            }
            s.rod(
                COPPER,
                Vec3::new(-16., y, 0.6),
                Vec3::new(-16., y + 2.3, 0.6),
                0.04,
            );
            s.ring(COPPER, Vec2::new(-16., 0.6), [0.1, 0.24], y + 2.2, y + 2.3);
        }
        "peeled" => {
            // They stuck cloth on God with glue, and pulled. He came off in one go. He's in Barcelona now, on a wall, looking the same.
            s.block(OAK, [-17., 5., 3.6, 1.8], y + 0.7, y + 1.);
            for (x, z) in [(-18.3, 4.05), (-15.7, 4.05), (-18.3, 5.95), (-15.7, 5.95)] {
                s.medal(
                    OAK,
                    Vec3::new(x, y + 0.6, z),
                    if z < 5. { Vec2::NEG_Y } else { Vec2::Y },
                    0.6,
                );
            }
            for (i, col) in [[82, 102, 152], [186, 76, 62], [226, 196, 122]]
                .into_iter()
                .enumerate()
            {
                let z = 4.5 + 0.5 * i as f32;
                s.beam(
                    col,
                    Vec3::new(-18.4, y + 1.24, z),
                    Vec3::new(-15.6, y + 1.24, z),
                    0.22,
                );
            }
            s.block([126, 96, 72], [-20.4, 5., 1.9, 0.7], y + 0.8, y + 1.6);
            s.block([126, 96, 72], [-21.5, 5., 0.7, 0.4], y + 1.5, y + 2.);
            for (x, z) in [(-21.1, 4.8), (-21.1, 5.2), (-19.7, 4.8), (-19.7, 5.2)] {
                s.rod(
                    [126, 96, 72],
                    Vec3::new(x, y, z),
                    Vec3::new(x, y + 0.9, z),
                    0.09,
                );
            }
            folk(s, &[(-14.4, 4.), (-14.2, 6.), (-22.4, 6.)], y);
        }
        _ => folk(s, &[(-16., 2.), (-17., 3.), (-15.4, -3.), (2., 16.)], y),
    }
    for (i, (x, z)) in [(-24., -16.), (24., -14.), (26., 10.), (-26., 14.)]
        .into_iter()
        .enumerate()
    {
        house(
            s,
            [168, 154, 134],
            [x, z, 9., 7.],
            6. + 1.5 * odd(i),
            2.6,
            &[1.4, 4.],
        );
    }
}
