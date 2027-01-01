//! Five in towns, and one of those is a tree.
use super::*;

/// The stone minaret at Figuig. It starts off square and then it changes its mind.
pub(super) fn figuig(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let high = |p: Vec2| LOW + 0.5 + 0.2 * slow(p, 0.09);
    ground(s, [82., 76.], [54, 50], high, |p, _, _| {
        mix([206, 166, 118], [186, 148, 104], 0.5 + 0.8 * slow(p, 0.08))
    });
    let y = high(Vec2::ZERO);
    let c: Colour = [186, 152, 116];
    s.block(c, [0., 0., 6., 6.], y - 0.7, y + 5.);
    door(s, [0., 3.], y, [1.1, 2.1]);
    if whole {
        s.post(tone(c, 8), Vec2::ZERO, &[(3., y + 4.9), (2.5, y + 17.4)], 8);
        s.post(
            tone(c, 16),
            Vec2::ZERO,
            &[(2.9, y + 17.3), (2.9, y + 18.)],
            8,
        );
        s.post(
            WHITE,
            Vec2::ZERO,
            &[(1.1, y + 17.9), (1., y + 19.2), (0., y + 20.)],
            8,
        );
        for k in 0..3 {
            s.block(
                DARK,
                [0., 2.45 - 0.13 * k as f32, 0.5, 0.5],
                y + 7.5 + 3. * k as f32,
                y + 8.5 + 3. * k as f32,
            );
        }
    } else {
        s.block(tone(c, -10), [7., 1., 4., 3.], y - 0.3, y + 1.1);
        folk(s, &[(5., 4.), (8., 4.4)], y);
    }
    house(s, tone(MUD, 14), [-13., -3., 18., 16.], y, [0.7, 4.]);
    for i in 0..64 {
        let (a, b) = ((i % 8) as f32, (i / 8) as f32);
        let p = Vec2::new(
            -63. + 17. * a + 3. * odd(i),
            -58. + 14.6 * b + 2. * odd(i + 70),
        );
        if p.y > -16. && p.y < 26. && p.x.abs() < 30. || odd(i + 140) < 0.14 || p.y > 32. {
            continue;
        }
        let c = tone(MUD, (30. * odd(i + 210)) as i32 - 15);
        house(
            s,
            c,
            [p.x, p.y, 11. + 3. * odd(i), 9. + 2. * odd(i + 7)],
            y,
            [0.7, 3.4 + 3. * odd(i + 280)],
        );
    }
    folk(s, &[(0., 12.), (2., 13.), (-8., 16.), (14., 15.)], y);
    palms(s, [78., 74.], 130, high, |p| p.y < 40.);
}

/// The Wilaya at Casablanca. The square's at `+z`.
pub(super) fn wilaya(s: &mut Site) {
    let high = |_: Vec2| LOW + 0.6;
    ground(s, [84., 78.], [8, 8], high, |_, _, _| [206, 196, 178]);
    let y = LOW + 0.6;
    let c: Colour = [238, 228, 206];
    for (x, z, l, w, h) in [
        (0., 19., 64., 11., 13.),
        (0., -23., 64., 11., 12.),
        (-26.5, -2., 11., 31., 12.),
        (26.5, -2., 11., 31., 12.),
        (0., -2., 9., 31., 11.),
    ] {
        s.block(c, [x, z, l, w], y - 0.5, y + h);
        s.block(
            [72, 132, 96],
            [x, z, l + 0.8, w + 0.8],
            y + h - 0.1,
            y + h + 0.6,
        );
    }
    for x in [-12.7, 12.7] {
        s.block([122, 152, 92], [x, -2., 15., 29.], y - 0.3, y + 0.5);
        for z in [-9., 5.] {
            palm(s, Vec2::new(x, z), y + 0.4, 7.);
        }
    }
    for i in 0..13 {
        let x = -28.2 + 4.7 * i as f32;
        if (x - 23.).abs() < 4. {
            continue;
        }
        door(s, [x, 24.5], y + 0.2, [2.6, 4.6]);
        door(s, [x, 24.5], y + 6.6, [1.6, 2.4]);
        door(s, [x, 24.5], y + 10., [1.2, 1.4]);
    }
    // The tower's got a clock on. It was for telling everybody it was the twentieth century.
    let at = [23., 21.5];
    s.block(tone(c, 4), [at[0], at[1], 8., 8.], y - 0.5, y + 38.);
    s.block([72, 132, 96], [at[0], at[1], 9., 9.], y + 37.9, y + 38.8);
    s.block(c, [at[0], at[1], 5., 5.], y + 38.7, y + 44.);
    s.taper(
        [72, 132, 96],
        [at[0], at[1], 6., 6.],
        y + 43.9,
        y + 47.,
        [0.3, 0.3],
    );
    for k in 0..4 {
        s.placed(Vec2::from(at), 0.5 * PI * k as f32, |s| {
            for v in 0..5 {
                door(s, [0., 4.], y + 7. + 4.6 * v as f32, [1., 2.4]);
            }
            s.patch(
                WHITE,
                Vec3::new(0., y + 31.5, 4.06),
                Vec2::Y,
                [-1.7, 1.7],
                [0., 3.4],
            );
            s.patch(
                DARK,
                Vec3::new(0., y + 33.1, 4.12),
                Vec2::Y,
                [-0.12, 0.12],
                [0., 1.4],
            );
            s.patch(
                DARK,
                Vec3::new(0., y + 33.1, 4.12),
                Vec2::Y,
                [0., 1.],
                [0., 0.24],
            );
            door(s, [0., 2.5], y + 39.6, [1.6, 3.]);
        });
    }
    for x in [-44., 44.] {
        for k in 0..5 {
            palm(s, Vec2::new(x, -36. + 18. * k as f32), y, 11.);
        }
    }
    s.post(
        [216, 206, 186],
        Vec2::new(-4., 52.),
        &[(7.4, y - 0.3), (7.4, y + 0.9)],
        24,
    );
    s.post(
        [116, 176, 186],
        Vec2::new(-4., 52.),
        &[(6.8, y + 0.8), (6.8, y + 1.)],
        24,
    );
    s.post(
        [226, 236, 236],
        Vec2::new(-4., 52.),
        &[(0.5, y + 0.9), (0.9, y + 3.), (0., y + 4.2)],
        8,
    );
    for i in 0..s.steps(60, 36, 0) {
        // Pigeons. There's a meeting.
        let p = Vec2::new(-34. + 68. * odd(i), 34. + 34. * odd(i + 80));
        if (p - Vec2::new(-4., 52.)).length() > 9. {
            s.boulder([142, 146, 160], p, y, 0.17);
        }
    }
    folk(
        s,
        &[
            (8., 40.),
            (10., 41.),
            (-18., 44.),
            (20., 56.),
            (-24., 62.),
            (2., 33.),
        ],
        y,
    );
}

/// Our Lady of Victories, Tetouan. The round garden's at `+z`.
pub(super) fn church(s: &mut Site) {
    let high = |_: Vec2| LOW + 0.6;
    ground(s, [66., 66.], [8, 8], high, |_, _, _| [212, 202, 184]);
    let y = LOW + 0.6;
    let c: Colour = [242, 214, 142];
    s.block(c, [0., -24., 15., 34.], y - 0.5, y + 11.);
    s.ridged([172, 86, 62], [0., -24., 16., 35.], y + 10.9, 4.);
    for d in [-1., 1.] {
        s.block(c, [10.4 * d, -24., 6., 32.], y - 0.5, y + 6.4);
        s.taper(
            [172, 86, 62],
            [10.2 * d, -24., 7., 33.],
            y + 6.3,
            y + 8.,
            [6., 33.],
        );
        for i in 0..5 {
            s.block(
                WHITE,
                [13.5 * d, -37. + 6.4 * i as f32, 0.7, 1.],
                y - 0.3,
                y + 6.,
            );
        }
    }
    // The front. It's the colour of custard.
    s.block(WHITE, [0., -6.6, 16., 1.6], y - 0.5, y + 12.);
    s.taper(WHITE, [0., -6.6, 16., 1.6], y + 11.9, y + 15.6, [3., 1.6]);
    s.block(c, [0., -5.9, 13., 0.7], y - 0.3, y + 11.4);
    door(s, [0., -5.5], y, [3., 5.]);
    door(s, [-4.4, -5.5], y, [1.6, 3.4]);
    door(s, [4.4, -5.5], y, [1.6, 3.4]);
    door(s, [0., -5.5], y + 7., [2., 2.6]);
    s.block(c, [-10.4, -8.4, 5.6, 5.6], y - 0.5, y + 19.);
    s.block(WHITE, [-10.4, -8.4, 6.2, 6.2], y + 14., y + 14.7);
    s.block(WHITE, [-10.4, -8.4, 6.2, 6.2], y + 18.9, y + 19.6);
    s.taper(
        [86, 136, 112],
        [-10.4, -8.4, 5.6, 5.6],
        y + 19.5,
        y + 23.4,
        [0.3, 0.3],
    );
    s.rod(
        OAK,
        Vec3::new(-10.4, y + 23., -8.4),
        Vec3::new(-10.4, y + 25., -8.4),
        0.08,
    );
    s.rod(
        OAK,
        Vec3::new(-11., y + 24.3, -8.4),
        Vec3::new(-9.8, y + 24.3, -8.4),
        0.08,
    );
    for k in 0..4 {
        s.placed(Vec2::new(-10.4, -8.4), 0.5 * PI * k as f32, |s| {
            door(s, [0., 2.8], y + 15.2, [1.7, 3.]);
        });
    }
    let mid = Vec2::new(0., 26.);
    s.post([196, 186, 166], mid, &[(20., y - 0.3), (20., y + 0.56)], 32);
    s.post(
        [126, 156, 92],
        mid,
        &[(18.4, y + 0.5), (18.4, y + 0.64)],
        32,
    );
    s.post([212, 206, 192], mid, &[(4.4, y + 0.5), (4.4, y + 1.2)], 20);
    s.post([116, 176, 186], mid, &[(3.9, y + 1.1), (3.9, y + 1.3)], 20);
    s.post(
        [226, 236, 236],
        mid,
        &[(0.4, y + 1.2), (0.7, y + 3.), (0., y + 4.)],
        8,
    );
    for i in 0..10 {
        let p = mid + Vec2::from_angle(TAU * i as f32 / 10.) * 14.;
        palm(s, p, y + 0.6, 8. + odd(i));
    }
    for (i, a) in [0.25, 0.8, 1.35, 1.9, 2.45, 2.95].into_iter().enumerate() {
        let p = mid + Vec2::from_angle(a) * 36.;
        s.placed(p, a + 0.5 * PI, |s| {
            s.block(
                tone(WHITE, -((16. * odd(i)) as i32)),
                [0., 0., 16., 9.],
                y - 0.5,
                y + 12.,
            );
            s.block([92, 142, 116], [0., 0., 16.6, 9.6], y + 11.9, y + 12.5);
            for v in 0..3 {
                for u in 0..4 {
                    let z = [-5.4 + 3.6 * u as f32, 4.5];
                    door(s, z, y + 0.3 + 4. * v as f32, [1.2, 2.5]);
                }
            }
        });
    }
    folk(
        s,
        &[
            (0., -1.),
            (2., 0.),
            (-6., 2.),
            (9., 3.),
            (-22., 20.),
            (23., 30.),
        ],
        y,
    );
}

/// Augustine's olive tree at Souk Ahras.
pub(super) fn olive(s: &mut Site) {
    let small = s.phase == Some("shade");
    let high = |p: Vec2| {
        LOW + 0.6
            + 4.4 * ease(36., 13., p.length())
            + 0.3 * slow(p, 0.09) * ease(12., 20., p.length())
    };
    ground(s, [72., 68.], [58, 54], high, |p, _, _| {
        if small {
            mix([142, 152, 86], [186, 172, 106], 0.5 + 0.8 * slow(p, 0.07))
        } else {
            mix([146, 152, 92], [206, 196, 176], ease(20., 34., p.length()))
        }
    });
    let y = high(Vec2::ZERO);
    let k = if small { 0.6 } else { 1. };
    let bark: Colour = [126, 112, 92];
    s.post(
        bark,
        Vec2::ZERO,
        &[
            (2. * k, y - 0.6),
            (1.3 * k, y + 1.4 * k),
            (1.4 * k, y + 3. * k),
        ],
        9,
    );
    for i in 0..5 {
        let a = Vec2::from_angle(TAU * i as f32 / 5. + 0.4);
        let from = Vec3::new(0., y + 2.6 * k, 0.);
        let to = Vec3::new(4. * k * a.x, y + 5.4 * k, 4. * k * a.y);
        s.beam(bark, from, to, 0.7 * k);
        s.boulder([126, 146, 102], Vec2::new(to.x, to.z), y + 4. * k, 3.1 * k);
    }
    s.boulder([136, 156, 112], Vec2::ZERO, y + 5. * k, 3.6 * k);
    if small {
        folk(s, &[(2.4, 2.)], y);
        s.block([236, 226, 202], [2.7, 2.5, 0.4, 0.3], y + 0.9, y + 1.2);
        // Those are pears. They're somebody else's, and he's still thinking about it.
        for i in 0..5 {
            s.boulder(
                [176, 186, 82],
                Vec2::new(3.6 + 0.4 * odd(i), 2.8 + 0.5 * odd(i + 9)),
                y,
                0.14,
            );
        }
        for i in 0..9 {
            let p = Vec2::from_angle(0.35 * i as f32 - 2.8) * 52.;
            let v = high(p);
            s.block([226, 212, 182], [p.x, p.y, 9., 7.], v - 0.7, v + 3.4);
            s.ridged([186, 102, 72], [p.x, p.y, 10., 8.4], v + 3.3, 1.8);
            door(s, [p.x, p.y + 3.5], v, [1., 2.]);
        }
    } else {
        s.ring([206, 196, 176], Vec2::ZERO, [7., 7.8], y - 0.5, y + 0.8);
        folk(s, &[(0., 11.), (3., 10.), (-9., 5.)], y);
        for i in 0..26 {
            let a = TAU * i as f32 / 26.;
            let p = Vec2::from_angle(a) * (46. + 13. * odd(i));
            if p.y > 34. && p.x.abs() < 14. {
                continue;
            }
            let v = high(p);
            let c = [[238, 226, 206], [226, 196, 156], [236, 236, 230]][i % 3];
            house(s, c, [p.x, p.y, 9.4, 8.], v, [0.7, 6. + 6. * odd(i + 40)]);
        }
        let (p, v) = (Vec2::new(-13., -9.), high(Vec2::new(-13., -9.)));
        s.block(WHITE, [p.x, p.y, 6., 6.], v - 1., v + 3.6);
        s.post(
            WHITE,
            p,
            &[(2.6, v + 3.5), (2.2, v + 5.), (0., v + 6.4)],
            12,
        );
        door(s, [p.x, p.y + 3.], v, [1.1, 2.1]);
    }
}

/// The old town of Boussemghoun, all in one lump, so the sun can only get at the outside.
pub(super) fn ksar(s: &mut Site) {
    let empty = s.phase == Some("empty");
    let high = |p: Vec2| {
        LOW + 0.6 + 7. * ease(40., 8., (p / Vec2::new(1.2, 1.)).length()) + 0.2 * slow(p, 0.09)
    };
    ground(s, [92., 84.], [66, 60], high, |p, _, _| {
        let c = mix([216, 166, 116], [196, 146, 102], 0.5 + 0.8 * slow(p, 0.07));
        mix(c, [122, 136, 82], ease(-46., -60., p.x))
    });
    for i in 0..81 {
        let (a, b) = ((i % 9) as f32 - 4., (i / 9) as f32 - 4.);
        let p = Vec2::new(8.6 * a + 1.4 * odd(i), 7.4 * b + 1.2 * odd(i + 90));
        if (p / Vec2::new(38., 31.)).length() > 1. || a == 0. && b > 0. {
            continue;
        }
        let v = high(p);
        let c = tone(MUD, (30. * odd(i + 180)) as i32 - 15);
        let (l, h) = (7.6, 3.4 + 3.4 * odd(i + 270));
        if !empty || odd(i + 31) > 0.5 || b > 2. {
            house(s, c, [p.x, p.y, l, 6.6], v, [1.8, h]);
        } else {
            let (x, z) = (p.x, p.y);
            for d in [-0.5, 0.5] {
                s.block(
                    c,
                    [x + d * (l - 0.7), z, 0.7, 6.6],
                    v - 1.8,
                    v + h * (0.3 + 0.6 * odd(i + 5)),
                );
                s.block(c, [x, z + d * 5.9, l - 1.4, 0.7], v - 1.8, v + 0.5 * h);
            }
        }
    }
    let p = Vec2::new(0., -2.);
    let v = high(p);
    s.taper(WHITE, [p.x, p.y, 4.4, 4.4], v - 1., v + 11., [3.4, 3.4]);
    s.taper(WHITE, [p.x, p.y, 1.8, 1.8], v + 10.9, v + 13., [1., 1.]);
    let gate = Vec2::new(0.6, 33.);
    let y = high(gate);
    for d in [-3., 3.] {
        s.block(tone(MUD, 10), [gate.x + d, gate.y, 3., 3.], y - 1., y + 5.);
    }
    s.block(tone(MUD, 10), [gate.x, gate.y, 9., 3.], y + 3.4, y + 5.6);
    if empty {
        folk(s, &[(1., 40.), (3., 41.)], high(Vec2::new(1., 40.)));
    } else {
        // That's butter, in the jar. It was for him. They've still got the jar.
        s.post(
            [192, 116, 76],
            Vec2::new(3.4, 37.),
            &[(0.3, y - 0.3), (0.6, y + 0.6), (0.3, y + 1.3)],
            8,
        );
        folk(
            s,
            &[(1., 38.), (3., 39.), (5., 38.4), (-4., 42.), (-8., 44.)],
            high(Vec2::new(1., 39.)),
        );
        camel(s, Vec2::new(18., 46.), 2.6, high(Vec2::new(18., 46.)));
    }
    palms(s, [88., 80.], 220, high, |p| {
        p.x > -50. && p.y < 52. || p.x > 30.
    });
}
