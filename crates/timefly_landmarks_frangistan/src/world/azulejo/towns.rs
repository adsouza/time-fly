//! Stairs, a temple, a castle, and some water going for a walk.
use super::*;

/// Bom Jesus. It's five hundred and eighty-three steps, and some people did it on their knees. There's a train as well.
pub(super) fn jesus(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [152, 148, 140];
    let hill: Colour = [96, 122, 76];
    // The church is at the top, at +x. The stairs come up from -x, this way, then that way, then this way.
    let top = 22.;
    s.block(hill, [44., 0., 60., 84.], 0., top);
    s.block(FLAGS, [40., 0., 50., 40.], top - 0.5, top + 0.3);
    let y = top + 0.3;
    let flights = 7;
    for k in 0..flights {
        let [lo, hi] = [k, k + 1].map(|j| 0.8 + (y - 0.8) * j as f32 / flights as f32);
        let x = -38. + 7.6 * k as f32;
        s.block(hill, [x + 26., 0., 60. - 6. * k as f32, 74.], 0., lo - 0.2);
        // Two lots of stairs that keep swapping sides, like plaits.
        for e in [-1., 1.] {
            let up = if k % 2 == 0 {
                Vec2::new(0., -e)
            } else {
                Vec2::new(0., e)
            };
            s.placed(Vec2::new(x, 6.6 * e), 0., |s| {
                climb(s, FLAGS, [0., 0., 3., 9.], [lo, hi], up, 12)
            });
            s.block(WHITE, [x + 2., 6.6 * e, 0.9, 12.4], lo - 0.4, hi + 1.);
            s.block(c, [x + 1.4, 6.6 * e, 0.5, 12.8], hi + 0.9, hi + 1.3);
            for z in [0.6, 12.4] {
                s.block(c, [x + 1.4, z * e, 0.9, 0.9], lo - 0.4, hi + 1.6);
                s.post(
                    c,
                    Vec2::new(x + 1.4, z * e),
                    &[
                        (0.34, hi + 1.6),
                        (0.2, hi + 2.4),
                        (0.3, hi + 2.7),
                        (0., hi + 3.2),
                    ],
                    7,
                );
            }
        }
        if k < 5 {
            // A tap for each bit of you. That one comes out of his eyes, and that one's his ears, and that one's his nose. It's all right, it's the smelling one.
            s.block(c, [x + 1.3, 0., 0.5, 2.2], lo - 0.3, lo + 2.6);
            s.boulder(tone(c, 20), Vec2::new(x + 0.96, 0.), lo + 1.9, 0.34);
            s.rod(
                POND,
                Vec3::new(x + 0.7, lo + 1.7, 0.),
                Vec3::new(x + 0.4, lo + 0.3, 0.),
                0.06,
            );
            s.block(POND, [x + 0.3, 0., 1.2, 1.4], lo - 0.3, lo + 0.3);
        }
    }
    if phase == "stairs" {
        s.block(WHITE, [36., 0., 16., 11.], y, y + 7.);
        s.ridged(TILE, [36., 0., 16.6, 11.6], y + 7., 2.6);
        s.light(OAK, Vec3::new(27.96, y, 0.), Vec2::NEG_X, [2., 3.6], true);
    } else {
        s.block(WHITE, [42., 0., 34., 14.], y, y + 13.);
        s.block(WHITE, [48., 0., 10., 25.], y, y + 13.);
        s.ridged(TILE, [44., 0., 32., 14.6], y + 13., 2.8);
        for e in [-1., 1.] {
            for x in [32., 38.] {
                s.light(
                    DARK,
                    Vec3::new(x, y + 6., 7.04 * e),
                    Vec2::new(0., e),
                    [1.6, 3.6],
                    true,
                );
            }
            s.block(c, [39., 7.06 * e, 20., 0.3], y + 12.2, y + 12.9);
            s.light(
                DARK,
                Vec3::new(48., y + 6.4, 12.54 * e),
                Vec2::new(0., e),
                [2., 4.],
                true,
            );
        }
        s.block(c, [24.4, 0., 2., 21.], y, y + 14.4);
        s.gabled(c, [24.4, 0., 2., 9.], [y + 14.4, y + 17.6]);
        for e in [-1., 1.] {
            s.block(WHITE, [26.4, 8.4 * e, 5., 5.], y, y + 17.);
            s.block(c, [26.4, 8.4 * e, 5.6, 5.6], y + 16.4, y + 17.);
            s.block(WHITE, [26.4, 8.4 * e, 4.2, 4.2], y + 17., y + 22.);
            for v in WAYS {
                s.light(
                    DARK,
                    point(Vec2::new(26.4, 8.4 * e) + 2.14 * v, y + 17.8),
                    v,
                    [1.4, 3.],
                    true,
                );
            }
            dome(s, c, Vec2::new(26.4, 8.4 * e), 2.2, y + 22., 3.4);
            spike(s, c, Vec2::new(26.4, 8.4 * e), y + 25., 3.);
            s.post(c, Vec2::new(23., 2.4 * e), &[(0.5, y), (0.42, y + 8.4)], 10);
        }
        s.light(OAK, Vec3::new(23.36, y, 0.), Vec2::NEG_X, [2.6, 5.], true);
        s.post(
            WHITE,
            Vec2::new(48., 0.),
            &[(5., y + 13.), (5., y + 17.)],
            12,
        );
        dome(s, c, Vec2::new(48., 0.), 5., y + 17., 5.);
        // The railway. The one at the top fills its tummy with water, and it's heavier, so it wins.
        for (k, t) in [(0., 0.24), (1., 0.74)] {
            let z = 25. + 4. * k;
            for e in [-0.6, 0.6] {
                s.beam(
                    [92, 88, 86],
                    Vec3::new(-44., 0.9, z + e),
                    Vec3::new(18., y + 0.2, z + e),
                    0.1,
                );
            }
            let [x, h] = [-44. + 62. * t, 0.9 + (y - 0.7) * t];
            s.block([232, 196, 82], [x, z, 5., 2.2], h + 0.2, h + 2.8);
            s.block([72, 52, 42], [x, z, 5.4, 2.6], h + 2.8, h + 3.);
            for v in [-1.6, 0., 1.6] {
                s.square_pane(
                    DARK,
                    Vec3::new(x + v, h + 1.2, z + 1.12),
                    Vec2::Y,
                    [1.1, 1.1],
                );
                s.square_pane(
                    DARK,
                    Vec3::new(x + v, h + 1.2, z - 1.12),
                    Vec2::NEG_Y,
                    [1.1, 1.1],
                );
            }
        }
        s.block(hill, [-13., 27., 62., 9.], 0., 0.8);
    }
    for i in 0..s.steps(18, 12, 6) {
        let e = if i % 2 == 0 { 1. } else { -1. };
        let x = -30. + 3.6 * i as f32;
        let lo = ((x + 38.) / 7.6 * 3.1).clamp(0.4, top - 1.);
        if e < 0. || x > 26. {
            aloft(
                s,
                Vec2::new(x, e * (24. + 8. * odd(i))),
                lo,
                7. + 3. * odd(i + 4),
                i,
            );
        }
    }
    folk(s, &[(-46., 1.), (-47., -2.), (-45., 4.)], 0.64);
    folk(s, &[(21., 5.), (20., -4.), (19., 8.)], y);
}

/// The Temple of Évora. It's Roman, and it lasted because they bricked it up and sold meat in it.
pub(super) fn evora(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block(FLAGS, [0., 0., 62., 48.], 0., 0.62);
    let top = y + 3.5;
    // The steps end's at +z, and the back's at -z. It's fifteen across and twenty-five deep.
    s.block(GRANITE, [0., 0., 15., 25.], 0., top);
    s.block(tone(GRANITE, 14), [0., 0., 15.6, 25.6], top - 0.4, top);
    let column = |s: &mut Site, x: f32, z: f32, h: f32| {
        s.post(
            [226, 222, 212],
            Vec2::new(x, z),
            &[(0.8, top), (0.8, top + 0.4)],
            12,
        );
        s.post(
            tone(GRANITE, 8),
            Vec2::new(x, z),
            &[(0.58, top + 0.4), (0.5, top + 0.4 + h)],
            s.steps(14, 10, 6),
        );
        if h > 6. {
            s.post(
                [232, 228, 218],
                Vec2::new(x, z),
                &[(0.52, top + 6.6), (0.86, top + 7.7), (0.9, top + 7.8)],
                8,
            );
        }
    };
    let whole = phase == "rome";
    let butcher = phase == "butcher";
    for i in 0..6 {
        for e in [-1., 1.] {
            let z = -11.6 + 3.6 * i as f32;
            let stands = whole || butcher || (e < 0. && i < 6) || (i < 3 && e > 0.);
            if stands {
                column(
                    s,
                    6.6 * e,
                    z,
                    if !whole && e > 0. && i == 2 { 1.2 } else { 6.2 },
                );
            }
        }
    }
    for x in [-3.4, 0., 3.4] {
        column(s, x, -11.6, 6.2);
        if whole {
            column(s, x, 6.4, 6.2);
        }
    }
    let lint = tone(GRANITE, 6);
    s.block(lint, [0., -11.6, 14.6, 1.2], top + 7.8, top + 8.7);
    s.block(lint, [-6.6, -2.6, 1.2, 19.], top + 7.8, top + 8.7);
    if whole {
        s.block(lint, [6.6, -2.6, 1.2, 19.], top + 7.8, top + 8.7);
        s.block(lint, [0., 6.4, 14.6, 1.2], top + 7.8, top + 8.7);
        s.block(WHITE, [0., -4., 10., 12.], top, top + 7.8);
        s.placed(Vec2::new(0., -2.6), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 20., 15.4], top + 8.7, 3.)
        });
        climb(
            s,
            tone(GRANITE, 10),
            [0., 14.8, 12., 5.4],
            [0.6, top],
            Vec2::NEG_Y,
            12,
        );
        // A pond on three sides, so it'd be there twice.
        for (a, b, l, w) in [
            (-10.6, -1., 3., 30.),
            (10.6, -1., 3., 30.),
            (0., -15., 24., 3.),
        ] {
            s.block(POND, [a, b, l, w], 0., y + 0.1);
        }
        folk(s, &[(2., 20.), (-3., 19.), (-4., 20.)], y);
    } else if butcher {
        // They filled in the gaps, and put pointy bits on. It smelt. For five hundred years it was the best-kept temple in Portugal, because it was full of sausages.
        s.block([206, 190, 156], [0., -2.6, 13., 17.6], top, top + 10.6);
        for (a, b) in [
            ((-6.4, -11.4), (6.4, -11.4)),
            ((-6.4, 6.2), (6.4, 6.2)),
            ((-6.4, -11.4), (-6.4, 6.2)),
            ((6.4, -11.4), (6.4, 6.2)),
        ] {
            s.merlons(
                [206, 190, 156],
                [Vec2::new(a.0, a.1), Vec2::new(b.0, b.1)],
                top + 10.6,
                1.8,
                [1., 1.2, 0.6],
            );
        }
        s.light(OAK, Vec3::new(0., top, 6.24), Vec2::Y, [2.2, 3.4], true);
        climb(s, GRANITE, [0., 14.4, 4., 4.4], [0.6, top], Vec2::NEG_Y, 10);
        s.beam(
            OAK,
            Vec3::new(-5., top + 3.2, 7.4),
            Vec3::new(5., top + 3.2, 7.4),
            0.08,
        );
        for i in 0..6 {
            s.block(
                [[186, 72, 66], [222, 172, 156]][i % 2],
                [
                    -4.4 + 1.4 * i as f32 + if i > 2 { 1.6 } else { 0. },
                    7.4,
                    0.4,
                    0.3,
                ],
                top + 1.7,
                top + 3.1,
            );
        }
        s.block([232, 226, 214], [2.6, 9., 2.4, 1.], top - 0.02, top + 0.9);
        folk(s, &[(4., 9.6), (2., 18.), (3.4, 19.), (-6., 17.)], y);
        s.boulder([142, 106, 72], Vec2::new(-5., 17.6), y + 0.3, 0.3);
    } else {
        folk(
            s,
            &[(12., 10.), (14., 12.), (-13., 6.), (4., 19.), (5., 20.)],
            y,
        );
        for i in 0..5 {
            s.block(
                tone(GRANITE, -8),
                [3. + 2. * odd(i), 3. + 1.8 * i as f32, 1.1, 0.8],
                top - 0.01,
                top + 0.5 + 0.3 * odd(i),
            );
        }
    }
    for (i, (x, z)) in [(-25., 18.), (26., -16.), (25., 15.)]
        .into_iter()
        .enumerate()
    {
        cork(s, Vec2::new(x, z), i);
    }
}

/// Guimarães Castle. It says on the wall in town that Portugal was born here. It'd be small, then.
pub(super) fn guimaraes(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([126, 146, 86], [0., 0., 96., 78.], 0., 0.66);
    let c = GRANITE;
    if phase == "first" {
        // A lady called Mumadona. She'd got some nuns, and there were Vikings.
        s.post(
            OAK,
            Vec2::ZERO,
            &[(3.4, 0.), (3.2, 8.4), (3.8, 8.5), (3.8, 9.6)],
            8,
        );
        s.post([152, 112, 72], Vec2::ZERO, &[(4.2, 9.6), (0., 12.6)], 8);
        let n = s.steps(54, 34, 16);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            if (a - 0.1).abs() > 0.12 {
                let p = Vec2::from_angle(a) * Vec2::new(22., 17.);
                s.post(tone(OAK, 14), p, &[(1.3, 0.), (1.3, 3.6), (0., 4.6)], 6);
            }
        }
        for (x, z) in [(-9., 5.), (8., -8.), (9., 6.)] {
            house(s, [186, 166, 132], [x, z, 6., 4.6], 2.6, 1.4, &[0.9]);
        }
        folk(s, &[(3., 6.), (4., 7.), (24., 1.), (25., -1.)], y);
        return;
    }
    // It's the shape of a shield. That's either clever or it was the shape of the rock.
    let line = [
        Vec2::new(-27., -8.),
        Vec2::new(-15., -18.),
        Vec2::new(8., -17.),
        Vec2::new(27., -3.),
        Vec2::new(24., 9.),
        Vec2::new(4., 18.),
        Vec2::new(-16., 17.),
        Vec2::new(-28., 6.),
    ];
    for i in 0..8 {
        let [a, b] = [line[i], line[(i + 1) % 8]];
        let d = b - a;
        let gate = i == 7;
        s.placed(0.5 * (a + b), d.to_angle(), |s| {
            s.block(
                tone(c, 4 * (i % 3) as i32 - 5),
                [0., 0., d.length(), 2.2],
                0.,
                9.,
            );
            if gate {
                s.light(DARK, Vec3::new(0., y, 1.14), Vec2::Y, [2.6, 4.4], true);
                s.light(DARK, Vec3::new(0., y, -1.14), Vec2::NEG_Y, [2.6, 4.4], true);
            }
        });
        s.merlons(c, [a, b], 9., 1.9, [1.1, 1.4, 0.7]);
        s.placed(a, d.to_angle(), |s| {
            s.block(tone(c, -6), [0., 0., 5.4, 5.4], 0., 13.4);
            for (p, q) in [
                ((-2.4, -2.4), (2.4, -2.4)),
                ((-2.4, 2.4), (2.4, 2.4)),
                ((-2.4, -2.4), (-2.4, 2.4)),
                ((2.4, -2.4), (2.4, 2.4)),
            ] {
                s.merlons(
                    tone(c, -6),
                    [Vec2::new(p.0, p.1), Vec2::new(q.0, q.1)],
                    13.4,
                    1.8,
                    [1.1, 1.5, 0.6],
                );
            }
        });
    }
    // The keep. You had to go in by a bridge, upstairs, from the wall.
    s.block(c, [0., 0., 9.4, 9.4], 0., 25.);
    for (p, q) in [
        ((-4.4, -4.4), (4.4, -4.4)),
        ((-4.4, 4.4), (4.4, 4.4)),
        ((-4.4, -4.4), (-4.4, 4.4)),
        ((4.4, -4.4), (4.4, 4.4)),
    ] {
        s.merlons(
            c,
            [Vec2::new(p.0, p.1), Vec2::new(q.0, q.1)],
            25.,
            2.1,
            [1.2, 1.9, 0.7],
        );
    }
    for v in WAYS {
        s.square_pane(DARK, point(4.74 * v, 16.), v, [0.5, 2.]);
    }
    s.square_pane(DARK, Vec3::new(0., 9.2, 4.74), Vec2::Y, [1.2, 2.2]);
    s.beam(OAK, Vec3::new(0., 9., 4.6), Vec3::new(0., 9., 16.6), 0.5);
    match phase {
        "stone" => {
            // The council wanted the stones, for doing the road. Somebody said no.
            for i in 0..5 {
                let p = Vec2::new(-38. - odd(i), -6. + 2.6 * i as f32);
                folk(s, &[(p.x, p.y)], y);
            }
            s.block(OAK, [-39., 10., 3.4, 1.8], y + 0.8, y + 1.2);
            for e in [-1., 1.] {
                s.beam(
                    OAK,
                    Vec3::new(-39., y + 0.8, 10. + e - 0.06),
                    Vec3::new(-39., y + 0.8, 10. + e + 0.06),
                    0.75,
                );
            }
            for i in 0..4 {
                s.boulder([82, 112, 62], line[i + 2] * 1.02, 6. + 2. * odd(i), 1.6);
            }
        }
        _ => {
            folk(s, &[(-34., 2.), (-36., -1.), (-35., 5.), (-12., 3.)], y);
            s.rod(
                [212, 212, 206],
                Vec3::new(0., 25., 0.),
                Vec3::new(0., 32., 0.),
                0.08,
            );
            s.block([46, 122, 72], [0.6, 0., 1.1, 0.06], 30., 32.);
            s.block([206, 42, 42], [2., 0., 1.7, 0.06], 30., 32.);
        }
    }
    for (i, (x, z)) in [(-41., 27.), (40., -28.), (37., 28.), (-40., -28.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + 4. * odd(i), i);
    }
}

/// The Amoreira Aqueduct, Elvas. It took ninety-three years, and then you could have a drink.
pub(super) fn elvas(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [206, 186, 148];
    let gap = 7.4;
    let bays = 20;
    let long = gap * bays as f32;
    s.block([186, 176, 112], [0., 0., long + 6., 44.], 0., 0.62);
    let built = if phase == "building" { 12 } else { bays };
    let tiers = [(0., 9.6), (9.6, 17.6), (17.6, 24.), (24., 29.)];
    // When it got too high they put another one on top. They did that four times. It's the only idea they had.
    for i in 0..=built {
        let x = -0.5 * long + gap * i as f32;
        s.block(tone(c, -4), [x, 0., 2., 3.4], 0., 29.);
        if i % 3 == 0 {
            s.post(
                c,
                Vec2::new(x, 2.4),
                &[(1.5, 0.), (1.4, 19.), (0., 22.)],
                s.steps(10, 8, 5),
            );
            s.post(
                c,
                Vec2::new(x, -2.4),
                &[(1.5, 0.), (1.4, 19.), (0., 22.)],
                s.steps(10, 8, 5),
            );
        }
        if i < built {
            for (k, (lo, hi)) in tiers.into_iter().enumerate() {
                let m = x + 0.5 * gap;
                s.arch_bay(c, [m, 0., gap, 2.2 - 0.1 * k as f32], hi - 3.6, 2.4, hi);
                let _ = lo;
            }
        }
    }
    let x1 = -0.5 * long + gap * built as f32;
    s.block(
        c,
        [0.5 * (x1 - 0.5 * long), 0., x1 + 0.5 * long + 2., 2.4],
        29.,
        31.,
    );
    if phase == "building" {
        for i in 0..5 {
            let x = x1 + 1. + 3.4 * i as f32;
            for z in [-3., 3.] {
                s.rod(
                    OAK,
                    Vec3::new(x, 0.5, z),
                    Vec3::new(x, 27. - 3. * i as f32, z),
                    0.12,
                );
            }
            s.beam(
                OAK,
                Vec3::new(x, 9. + 0.5 * i as f32, -3.4),
                Vec3::new(x, 9. + 0.5 * i as f32, 3.4),
                0.12,
            );
        }
        for h in [5., 10., 14.] {
            s.block([172, 136, 92], [x1 + 7.6, 0., 14., 6.], h, h + 0.14);
            folk(s, &[(x1 + 4., 1.), (x1 + 8., -1.)], h + 0.14);
        }
        for i in 0..12 {
            s.block(
                tone(c, -8),
                [x1 + 24. + 6. * odd(i), -9. + 1.6 * i as f32, 1.3, 0.9],
                0.,
                1. + 0.6 * odd(i + 3),
            );
        }
        // Everybody's paying for it, a bit on the meat and a bit on the wine. It's a tax, and it's called Royal Water. Nobody's had any.
        s.block(OAK, [20., 14., 2., 1.], y, y + 0.8);
        folk(
            s,
            &[
                (20., 13.),
                (22., 15.),
                (23., 15.4),
                (24., 14.7),
                (25., 15.2),
            ],
            y,
        );
    } else {
        for (i, (x, z)) in [(-60., 14.), (-30., -15.), (34., 16.), (58., -14.)]
            .into_iter()
            .enumerate()
        {
            cork(s, Vec2::new(x, z), i);
        }
        folk(s, &[(-10., 9.), (-11., 10.), (4., -8.), (12., 6.)], y);
        {
            for i in (1..bays).step_by(4) {
                let p = Vec2::new(-0.5 * long + gap * i as f32, 0.4);
                s.post([112, 92, 72], p, &[(0.6, 31.), (0.9, 31.6), (0.7, 31.7)], 7);
                s.boulder(WHITE, p, 32.4, 0.3);
            }
        }
    }
}
