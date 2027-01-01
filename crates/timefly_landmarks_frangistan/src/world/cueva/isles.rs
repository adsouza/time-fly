//! The islands. You can tell, because everything's facing out.
use super::*;

/// La Concepción, La Laguna. They named the town after a lake, and then the lake went.
pub(super) fn laguna(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let lava: Colour = [112, 98, 92];
    s.block(FLAGS, [0., 0., 72., 50.], 0., 0.62);
    // Three long roofs side by side, and the walls white, and the corners black, because that's what a volcano gives you.
    let (l, w) = (40., 8.4);
    for i in 0..3 {
        let z = w * (i as f32 - 1.);
        let hi = if i == 1 { 9.4 } else { 7.6 };
        s.block(WHITE, [6., z, l, w], 0., hi);
        s.ridged(TILE, [6., z, l + 0.8, w + 0.5], hi, 2.6);
    }
    for (x, z) in [(-14., -12.6), (-14., 12.6), (26., -12.6), (26., 12.6)] {
        s.block(lava, [x, z, 0.9, 0.9], 0., 7.7);
    }
    for x in along(34., 6) {
        for e in [-1., 1.] {
            s.light(
                DARK,
                Vec3::new(6. + x, 3.4, 12.64 * e),
                Vec2::new(0., e),
                [1.2, 2.6],
                true,
            );
        }
    }
    s.block(lava, [-14.2, 0., 0.5, 4.6], 0., 5.8);
    s.light(OAK, Vec3::new(-14.5, y, 0.), Vec2::NEG_X, [2.6, 4.4], true);
    if phase == "first" {
        // The first tower was a bell on a stick. The lake's still here, it's got ducks on.
        for e in [-1., 1.] {
            s.beam(
                OAK,
                Vec3::new(-20., 0.4, -8. + 1.3 * e),
                Vec3::new(-20., 6.4, -8. + 0.6 * e),
                0.16,
            );
        }
        s.beam(
            OAK,
            Vec3::new(-20., 6.2, -9.),
            Vec3::new(-20., 6.2, -7.),
            0.14,
        );
        s.post(
            COPPER,
            Vec2::new(-20., -8.),
            &[(0.5, 4.9), (0.34, 5.5), (0.1, 5.9)],
            9,
        );
        s.post(
            [126, 156, 166],
            Vec2::new(-26., 14.),
            &[(8., 0.), (8., y + 0.06)],
            16,
        );
        for i in 0..5 {
            let p = Vec2::new(-30. + 2. * i as f32, 12. + 4. * odd(i));
            s.boulder([142, 112, 82], p, y + 0.16, 0.26);
            s.boulder([56, 96, 72], p + Vec2::new(0.26, 0.), y + 0.42, 0.12);
        }
    } else {
        // This one's grey all the way up, and it's got a cap on like a pepper pot. It's got the loudest bell in the Canaries.
        let p = Vec2::new(-10., -17.);
        let mut lo = 0.;
        for (k, (hi, half)) in [(7.2, 3.3), (13.2, 3.1), (18.6, 2.9), (23., 2.7)]
            .into_iter()
            .enumerate()
        {
            s.block(
                tone(lava, 5 * (k % 2) as i32),
                [p.x, p.y, 2. * half, 2. * half],
                lo,
                hi,
            );
            s.block(
                [152, 138, 126],
                [p.x, p.y, 2. * half + 0.6, 2. * half + 0.6],
                hi - 0.4,
                hi,
            );
            for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let q = p + (half + 0.04) * v;
                if k == 3 {
                    s.light(DARK, point(q, lo + 0.6), v, [1.9, 3.], true);
                } else {
                    s.light(DARK, point(q, lo + 2.4), v, [1.1, 2.2], true);
                }
            }
            lo = hi;
        }
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let w = v.perp();
            s.beam(
                OAK,
                point(p + 3.2 * v - 3.2 * w, 19.6),
                point(p + 3.2 * v + 3.2 * w, 19.6),
                0.08,
            );
        }
        s.post(lava, p, &[(2.3, 23.), (2.3, 24.6), (2.5, 24.8)], 8);
        dome(s, [146, 132, 120], p, 2.2, 24.8, 2.2);
        s.post(COPPER, p, &[(0.2, 26.8), (0.05, 28.)], 6);
        if phase == "now" {
            for (i, (x, z)) in [(-26., 15.), (-28., -2.), (-22., -20.)]
                .into_iter()
                .enumerate()
            {
                palm(s, Vec2::new(x, z), 0.5, 9. + 4. * odd(i), i);
            }
        }
    }
    for (i, z) in [-19., 19.].into_iter().enumerate() {
        house(
            s,
            [[238, 206, 132], [226, 162, 132]][i],
            [24., z, 12., 7.],
            6.4,
            2.,
            &[1.4, 4.],
        );
    }
    folk(s, &[(-19., 2.), (-20., 3.), (-18., -2.), (-22., 6.)], y);
}

/// Dalt Vila, Ibiza. There's a church on top of a wall on top of a hill, and it's all because of the Turks.
pub(super) fn ibiza(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 8.7;
    let c: Colour = [218, 196, 156];
    let walled = phase != "parish";
    let foot = if walled { c } else { tone(c, -22) };
    // The wall leans back, so a cannonball goes up it and gets lost.
    let plan = [
        Vec2::new(-34., -20.),
        Vec2::new(-46., -28.),
        Vec2::new(-49., 4.),
        Vec2::new(-34., 22.),
        Vec2::new(34., 24.),
        Vec2::new(38., -18.),
    ];
    s.polygon(foot, &plan, 0., 8.);
    s.polygon([196, 180, 148], &plan.map(|p| 0.96 * p), 8., y - 0.02);
    if walled {
        for i in 0..plan.len() {
            let [a, b] = [plan[i], plan[(i + 1) % plan.len()]];
            s.girder(
                c,
                1.6,
                point(0.98 * a, 9.8),
                point(0.98 * b, 9.8),
                [7.6, 7.6],
            );
            s.beam(tone(c, 12), point(1.004 * a, 7.), point(1.004 * b, 7.), 0.3);
        }
        for (x, z) in [(-46., -28.), (-49., 4.)] {
            let p = 0.98 * Vec2::new(x, z);
            s.post(c, p, &[(1.2, 6.), (1.3, 11.8), (0., 13.)], 8);
        }
    }
    // The church, thirty-eight and a half metres. It's long and it's plain, and it's been whitewashed inside.
    let (x, l, w) = (6., 38.5, 13.);
    let hi = y + if walled { 13. } else { 10. };
    s.block([232, 218, 188], [x, 0., l, w], 8., hi);
    s.ridged(TILE, [x, 0., l + 0.6, w + 0.6], hi, 2.);
    for t in along(32., 6) {
        for e in [-1., 1.] {
            s.block([222, 206, 174], [x + t, 7.4 * e, 1.2, 1.8], 8., hi - 1.4);
            s.light(
                DARK,
                Vec3::new(x + t + 2.6, hi - 5., 6.54 * e),
                Vec2::new(0., e),
                [1.2, 2.6],
                true,
            );
        }
    }
    s.light(
        OAK,
        Vec3::new(x - 19.3, y, 0.),
        Vec2::NEG_X,
        [2.4, 4.2],
        true,
    );
    // The tower's got a side that's not the same as the other sides. It was there first.
    let t = |k: f32| {
        [
            Vec2::new(22. - 3.8 * k, -7. - 4.4 * k),
            Vec2::new(22. + 4.6 * k, -7. - 3.4 * k),
            Vec2::new(22. + 3.6 * k, -7. + 3.6 * k),
            Vec2::new(22. - 3.8 * k, -7. + 3. * k),
        ]
    };
    s.polygon(tone(c, -8), &t(1.), 8., y + 17.);
    s.polygon(tone(c, 6), &t(1.12), y + 16.4, y + 17.);
    s.polygon(tone(c, -4), &t(0.9), y + 17., y + 23.);
    s.polygon(tone(c, 6), &t(1.02), y + 22.4, y + 23.);
    for (p, v) in [
        (Vec2::new(18.4, -7.4), Vec2::NEG_X),
        (Vec2::new(22., -11.), Vec2::NEG_Y),
    ] {
        s.light(DARK, point(p + 0.24 * v, y + 18.), v, [1.7, 3.6], true);
    }
    s.post(
        tone(c, -4),
        Vec2::new(22.1, -7.2),
        &[(2.6, y + 23.), (0.3, y + 28.), (0., y + 28.6)],
        6,
    );
    if walled {
        for (a, b) in [(-38., -12.), (-40., -6.), (-41., 0.)] {
            // They still point at Africa. Nobody's told them.
            s.beam(
                [62, 66, 66],
                Vec3::new(a, 9.7, b),
                Vec3::new(a - 3.4, 10., b - 0.6),
                0.24,
            );
            s.block(OAK, [a, b, 2.2, 1.], y - 0.02, 9.6);
        }
    } else {
        s.rod(
            OAK,
            Vec3::new(-30., y, 10.),
            Vec3::new(-30., y + 5., 10.),
            0.08,
        );
        s.block([216, 172, 62], [-28.9, 10., 2.2, 0.06], y + 3.6, y + 5.);
    }
    for (i, (x, z)) in [(-22., 15.), (-12., 17.), (0., 17.4), (12., 17.), (24., 17.)]
        .into_iter()
        .enumerate()
    {
        let hi = y + 4. + 2.4 * odd(i + 3);
        s.block(WHITE, [x, z, 8., 6.], 8., hi);
        s.block(tone(WHITE, -14), [x, z, 8.3, 6.3], hi - 0.5, hi + 0.06);
        for t in [-2.2, 1.6] {
            s.square_pane(
                DARK,
                Vec3::new(x + t, y + 2., z + 3.04),
                Vec2::Y,
                [0.9, 1.3],
            );
        }
        s.square_pane(DARK, Vec3::new(x + 4.04, y + 2., z), Vec2::X, [0.9, 1.3]);
        s.square_pane(
            [86, 122, 156],
            Vec3::new(x, y + 0.6, z - 3.04),
            Vec2::NEG_Y,
            [1., 2.],
        );
    }
    folk(s, &[(-19., 2.), (-22., -3.), (-24., 0.), (-26., 4.)], y);
    if phase == "now" {
        folk(s, &[(-30., -10.), (-31., -9.), (-29., -8.), (-20., -6.)], y);
        palm(s, Vec2::new(-27., -13.), 8.4, 7., 2);
    }
}

/// The Torre des Verger. One man, one candle, all of the sea. If he saw a pirate he lit a fire, and the next one lit his.
pub(super) fn verger(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 4.7;
    let c: Colour = [206, 178, 138];
    // Steps, all the way down to the sea, for people to grow tomatoes on. They've made a mountain into stairs with no cement.
    for k in 0..4 {
        let t = k as f32;
        s.block(
            [142, 148, 92],
            [-6. + 5. * t, 3. * t, 62. - 12. * t, 46. - 9. * t],
            0.,
            1.1 + 1.2 * t,
        );
        s.block(
            [186, 170, 142],
            [-6. + 5. * t, 3. * t - 23. + 4.5 * t, 62. - 12. * t, 0.8],
            0.,
            1.2 + 1.2 * t,
        );
        for i in 0..s.steps(7, 5, 3) {
            let x = -32. + 8. * i as f32 + 4. * t;
            if k < 3 && (x - 9.).abs() > 7. {
                let p = Vec2::new(x, -20.6 + 7.5 * t);
                s.post(
                    [116, 102, 86],
                    p,
                    &[(0.3, 1. + 1.2 * t), (0.2, 2.2 + 1.2 * t)],
                    6,
                );
                s.boulder([126, 146, 102], p, 2.9 + 1.2 * t, 1. + 0.4 * odd(i + 7 * k));
            }
        }
    }
    let p = Vec2::new(9., 9.);
    s.post(
        c,
        p,
        &[(2.5, 4.), (2.1, y + 6.6), (2.3, y + 6.8), (2.3, y + 7.8)],
        s.steps(16, 12, 8),
    );
    s.square_pane(
        DARK,
        Vec3::new(p.x, y + 2.8, p.y - 2.4),
        Vec2::NEG_Y,
        [0.8, 1.5],
    );
    if s.near() {
        // You go up a ladder and pull it in after you. That's the lock.
        for e in [-0.3, 0.3] {
            s.rod(
                OAK,
                Vec3::new(p.x + e, y, p.y - 4.),
                Vec3::new(p.x + e, y + 2.9, p.y - 2.4),
                0.05,
            );
        }
        for k in 0..7 {
            let t = k as f32 / 7.;
            s.rod(
                OAK,
                Vec3::new(p.x - 0.3, y + 2.9 * t, p.y - 4. + 1.6 * t),
                Vec3::new(p.x + 0.3, y + 2.9 * t, p.y - 4. + 1.6 * t),
                0.03,
            );
        }
    }
    climb(s, [186, 170, 142], [9., 1.6, 1.6, 6.], [3.4, y], Vec2::Y, 5);
    match phase {
        "fire" => {
            s.post(
                [240, 132, 46],
                p,
                &[(0.9, y + 7.6), (0.5, y + 8.6), (0., y + 9.8)],
                7,
            );
            folk(s, &[(6., 3.8), (12., 4.4)], y);
        }
        "archduke" => {
            // He could have had a palace. He had several. He sat here.
            folk(s, &[(5.4, 4.2)], y);
            s.block(OAK, [6.6, 4.2, 0.9, 0.7], y + 0.6, y + 0.72);
            s.rod(
                OAK,
                Vec3::new(6.6, y, 4.2),
                Vec3::new(6.6, y + 0.7, 4.2),
                0.05,
            );
            s.block(WHITE, [6.6, 4.2, 0.5, 0.4], y + 0.72, y + 0.76);
        }
        _ => {
            folk(s, &[(4., 3.), (5., 4.), (13., 4.), (14., 5.), (6., 13.)], y);
            for i in 0..6 {
                s.rod(
                    [112, 116, 118],
                    Vec3::new(1. + 3. * i as f32, y, 1.6),
                    Vec3::new(1. + 3. * i as f32, y + 1., 1.6),
                    0.04,
                );
            }
        }
    }
}
