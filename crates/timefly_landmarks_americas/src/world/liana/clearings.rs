//! A farm, a hole, and a wood that's asleep.
use super::*;

/// La Casona, at Santa Rosa: a long white farmhouse that things keep happening to. The front's at `+z`.
pub(super) fn casona(s: &mut Site) {
    let phase = s.phase.unwrap_or("again");
    let half = [160., 130.];
    let high = |p: Vec2| {
        1. + 7. * ease(-24., -74., p.y) + 0.9 * wobble(p, 0.06, 0.07) * ease(40., 70., p.length())
    };
    ground(s, half, [110, 92], high, |p, _, _| {
        let dry = mix(
            [186, 172, 106],
            [146, 156, 86],
            0.5 + 0.5 * wobble(p, 0.07, 0.09),
        );
        if phase == "quiet" {
            dry
        } else {
            mix(
                dry,
                [196, 166, 126],
                1.3 - 0.028 * (p - Vec2::new(0., 16.)).length(),
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let house = phase != "quiet";
    jungle(s, half, 360, 10., false, hi, |p| {
        !house
            || (p.x.abs() > 74. || p.y < -26. || p.y > 66.) && odd((p.x.abs() * 3.) as usize) > 0.2
    });
    // The guanacaste tree. It's wider than it's tall, and it's got ears instead of fruit.
    let p = Vec2::new(52., 34.);
    let y = hi(p);
    s.post(
        [142, 126, 106],
        p,
        &[(1.4, y - 0.4), (0.9, y + 3.), (0.8, y + 6.)],
        9,
    );
    for i in 0..7 {
        let v = 6.6 * Vec2::from_angle(0.9 * i as f32) * if i == 6 { 0. } else { 1. };
        s.beam(
            [142, 126, 106],
            point(p, y + 5.),
            point(p + v, y + 8.4),
            0.3,
        );
        s.boulder(
            tone([106, 142, 66], 3 * i),
            p + v,
            y + 9.6 + 0.8 * f32::from(i == 6),
            4.4,
        );
    }
    if !house {
        for i in 0..5 {
            let p = Vec2::new(-20. + 9. * i as f32, 20. + 6. * odd(i + 3));
            beast(
                s,
                [146, 108, 72],
                p,
                0.8 * i as f32,
                hi(p),
                [1.1, 0.4, 0.5],
                0.7,
            );
        }
        return;
    }
    let g = 1. + LOW;
    let [plinth, wall, tile] = [[142, 134, 122], [236, 228, 208], [176, 98, 68]];
    // Three sides of a square. The fourth side's the hill, which came free.
    for [x, z, l, w] in [
        [0., 0., 44., 9.],
        [-17.6, -13., 8.8, 17.],
        [17.6, -13., 8.8, 17.],
    ] {
        s.block(plinth, [x, z, l + 5., w + 5.], g - 1., g + 1.1);
        s.block(wall, [x, z, l, w], g + 1., g + 4.8);
    }
    s.ridged(tile, [0., 0., 50., 15.], g + 4.5, 4.4);
    for x in [-17.6, 17.6] {
        s.placed(Vec2::new(x, -14.), 0.5 * PI, |s| {
            s.ridged(tile, [0., 0., 20., 14.4], g + 4.46, 4.);
        });
    }
    for i in 0..12 {
        let x = -23. + 4.18 * i as f32;
        s.block(OAK, [x, 6.6, 0.3, 0.3], g + 1., g + 4.8);
    }
    for i in 0..7 {
        let x = -18. + 6. * i as f32;
        let door = i % 2 == 1;
        let at = Vec3::new(x, g + if door { 1.1 } else { 2. }, 4.5);
        pane(
            s,
            [96, 72, 52],
            at,
            Vec2::Y,
            [1.5, if door { 2.6 } else { 1.5 }],
        );
    }
    for i in 0..4 {
        s.block(
            plinth,
            [0., 7.4 + 0.6 * i as f32, 7., 0.7],
            g - 0.6,
            g + 1. - 0.26 * i as f32,
        );
    }
    // Stone walls for keeping cows in. Everybody else has used them for hiding behind.
    for [x, z, l, w] in [
        [-46., 6., 1.2, 44.],
        [-37., 27.6, 19., 1.2],
        [-37., -15.6, 19., 1.2],
        [-28., 20., 1.2, 14.],
    ] {
        s.block([152, 144, 132], [x, z, l, w], g - 0.8, g + 1.5);
    }
    match phase {
        "battle" => {
            for i in 0..s.steps(36, 36, 18) {
                let p = Vec2::new(-24. + 4.4 * (i % 12) as f32, 34. + 4. * (i / 12) as f32);
                folk(s, &[(p.x, p.y)], hi(p));
                if s.near() {
                    s.rod(
                        SOOT,
                        point(p + Vec2::new(0.3, 0.2), hi(p) + 0.9),
                        point(p + Vec2::new(0.4, -0.8), hi(p) + 1.4),
                        0.04,
                    );
                }
            }
            for i in 0..9 {
                s.boulder(
                    [228, 226, 220],
                    Vec2::new(-16. + 4. * i as f32, 9.6 + odd(i + 5)),
                    g + 3. + 1.4 * odd(i + 15),
                    1.1,
                );
            }
            let p = Vec2::new(4., 50.);
            s.rod(OAK, point(p, hi(p)), point(p, hi(p) + 5.), 0.06);
            for (k, c) in [[52, 82, 152], LIME, [196, 52, 52], LIME, [52, 82, 152]]
                .into_iter()
                .enumerate()
            {
                let y = hi(p) + 4.9 - 0.32 * k as f32;
                s.block(c, [p.x + 1.3, p.y, 2.5, 0.06], y - 0.32, y);
            }
        }
        "farm" | "cows" => {
            for i in 0..13 {
                let p = if i < 6 {
                    Vec2::new(-42. + 2.2 * i as f32, 8. + 10. * odd(i + 5) - 6.)
                } else {
                    Vec2::new(-30. + 11. * (i - 6) as f32, 40. + 14. * odd(i + 5))
                };
                let c = [[206, 188, 162], [142, 98, 68], [92, 76, 66]][i % 3];
                beast(s, c, p, 0.9 * i as f32, hi(p), [1.7, 0.7, 0.8], 0.8);
            }
            let p = Vec2::new(12., 24.);
            beast(s, [122, 82, 58], p, 0.3, hi(p), [1.6, 0.6, 0.8], 0.9);
            folk(s, &[(12., 24.)], hi(p) + 1.2);
            folk(s, &[(-6., 5.6), (-4., 6.)], g + 1.1);
        }
        "again" => {
            folk(
                s,
                &[(-10., 14.), (-8., 15.), (-5., 14.), (2., 16.), (4., 17.)],
                hi(Vec2::new(0., 15.)),
            );
            // It's got little sprinklers now, and something red to break in case.
            s.block([206, 52, 46], [-20., 4.8, 0.5, 0.4], g + 2., g + 2.9);
            let p = Vec2::new(-14., 22.);
            s.block(OAK, [p.x, p.y, 2., 0.16], hi(p) + 1., hi(p) + 2.1);
            for x in [-0.9, 0.9] {
                s.block(OAK, [p.x + x, p.y, 0.16, 0.16], hi(p) - 0.4, hi(p) + 1.2);
            }
        }
        _ => {}
    }
}

/// A small steam engine, with the forest's elbows in its windows if `old`.
fn engine(s: &mut Site, [x, z]: [f32; 2], turn: f32, lo: f32, old: bool) {
    let [body, dark] = if old {
        [RUST, [112, 68, 50]]
    } else {
        [[62, 82, 66], SOOT]
    };
    s.placed(Vec2::new(x, z), turn, |s| {
        s.block(dark, [0., 0., 6.4, 1.9], lo + 0.6, lo + 1.1);
        s.beam(
            body,
            Vec3::new(-0.6, lo + 1.9, 0.),
            Vec3::new(3., lo + 1.9, 0.),
            0.75,
        );
        s.block(body, [-2., 0., 2., 2.], lo + 1.1, lo + 2.3);
        s.block(dark, [-2., 0., 2.4, 2.3], lo + 3.2, lo + 3.4);
        for (u, v) in [(-2.9, -0.9), (-2.9, 0.9), (-1.1, -0.9), (-1.1, 0.9)] {
            s.block(body, [u, v, 0.16, 0.16], lo + 2.2, lo + 3.3);
        }
        s.post(
            dark,
            Vec2::new(2.4, 0.),
            &[(0.2, lo + 2.5), (0.24, lo + 3.7), (0.42, lo + 4.)],
            8,
        );
        s.post(
            body,
            Vec2::new(0.8, 0.),
            &[(0.3, lo + 2.5), (0.3, lo + 3.), (0., lo + 3.3)],
            8,
        );
        for u in [-2., 0., 2.] {
            for v in [-0.9, 0.9] {
                s.beam(
                    dark,
                    Vec3::new(u, lo + 0.62, v - 0.08),
                    Vec3::new(u, lo + 0.62, v + 0.08),
                    0.6,
                );
            }
        }
        if old {
            for i in 0..6 {
                s.boulder(
                    [92, 132, 66],
                    Vec2::new(-2.6 + odd(i + 5) * 5.4, 1.6 * odd(i + 15) - 0.8),
                    lo + 1.4 + 1.6 * odd(i + 25),
                    0.7,
                );
            }
            s.beam(
                [132, 112, 88],
                Vec3::new(-2., lo, 0.),
                Vec3::new(-2.4, lo + 8., 0.3),
                0.22,
            );
            s.boulder([86, 126, 62], Vec2::new(-2.4, 0.3), lo + 9., 2.6);
        }
    });
}

/// Cana, in the Darién: there's gold in that hill, and a town that comes and goes.
pub(super) fn cana(s: &mut Site) {
    let phase = s.phase.unwrap_or("birds");
    let half = [210., 170.];
    let hill = |p: Vec2| (p - Vec2::new(-20., -190.)).length();
    let high = |p: Vec2| {
        1. + 62. * ease(168., 60., hill(p))
            + 1.6 * wobble(p, 0.05, 0.06) * ease(46., 90., (p - Vec2::new(0., 24.)).length())
    };
    let busy = matches!(phase, "gold" | "train");
    let plaza = |p: Vec2| ((p - Vec2::new(0., 26.)) / Vec2::new(88., 40.)).length();
    ground(s, half, [126, 104], high, |p, _, _| {
        let c = tone(FLOOR, (14. * wobble(p, 0.08, 0.09)) as i32);
        if busy {
            mix(
                c,
                [186, 142, 98],
                2.4 - 2.2 * plaza(p) + 0.3 * wobble(p, 0.2, 0.2),
            )
        } else if phase == "birds" && (p.y - 48.).abs() < 9. && p.x.abs() < 120. {
            [146, 166, 86]
        } else {
            c
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.3;
    jungle(s, half, 710, 21., true, hi, |p| {
        let mouth = p.distance(Vec2::new(-20., -30.)) < 13.;
        match phase {
            "gold" | "train" => plaza(p) > 1.05 && !mouth,
            "birds" => {
                !(p.y > 34. && p.y < 62. && p.x.abs() < 126.)
                    && !(p.y > 6. && p.y < 40. && p.x > 6. && p.x < 60.)
                    && !mouth
                    && p.distance(Vec2::new(-32., 14.)) > 9.
            }
            "rust" => !mouth && p.distance(Vec2::new(-32., 14.)) > 7.,
            _ => true,
        }
    });
    if phase == "quiet" {
        return;
    }
    // The way in. It's called Espíritu Santo, and it's very dark for one.
    let m = Vec2::new(-20., -26.);
    let y = 1. + LOW;
    s.block([126, 112, 96], [m.x, m.y - 5., 11., 9.], y - 1., y + 5.6);
    pane(
        s,
        [26, 24, 26],
        Vec3::new(m.x, y - 0.2, m.y - 0.48),
        Vec2::Y,
        [3., 3.2],
    );
    for x in [-1.8, 1.8] {
        s.block(OAK, [m.x + x, m.y - 0.3, 0.5, 0.6], y - 0.6, y + 3.4);
    }
    s.block(OAK, [m.x, m.y - 0.3, 4.6, 0.7], y + 3.3, y + 3.9);
    let g = hi(Vec2::new(0., 26.));
    match phase {
        "gold" => {
            gold_camp(s, g, y, &plaza);
        }
        "train" => {
            gold_train(s, g);
        }
        "gone" => {
            for i in 0..6 {
                let p = Vec2::new(-30. + 13. * i as f32, 14. + 9. * odd(i + 5));
                s.broken([152, 142, 122], [p.x, p.y, 7., 0.8], hi(p) - 0.5, 1.6);
            }
        }
        _ => {
            engine(s, [-32., 14.], 0.5, hi(Vec2::new(-32., 14.)) - 0.6, true);
            s.post(RUST, Vec2::new(-38., 4.), &[(1., 1.), (0.8, 7.)], 9);
            if phase == "birds" {
                let y = hi(Vec2::new(30., 22.));
                s.block([152, 122, 92], [30., 22., 26., 10.], y - 0.2, y + 0.8);
                s.block([206, 192, 152], [30., 20.6, 24., 7.], y + 0.7, y + 3.6);
                s.ridged([112, 142, 122], [30., 22., 27., 11.6], y + 3.5, 2.6);
                for i in 0..5 {
                    pane(
                        s,
                        PANE,
                        Vec3::new(20.6 + 4.7 * i as f32, y + 1.5, 24.1),
                        Vec2::Y,
                        [1.6, 1.3],
                    );
                }
                // They're looking at a small brown one. It's the best small brown one there is.
                folk(s, &[(24., 32.), (26., 33.), (28., 32.4), (29., 34.)], y);
                for i in 0..6 {
                    let at = Vec3::new(
                        8. + 10. * i as f32,
                        17. + 7. * odd(i + 3),
                        40. + 12. * odd(i + 33),
                    );
                    glider(
                        s,
                        [[226, 62, 52], [62, 112, 202], [92, 172, 82]][i % 3],
                        at,
                        0.5,
                        1.2,
                    );
                }
            }
        }
    }
}

fn gold_camp(s: &mut Site, g: f32, y: f32, plaza: &dyn Fn(Vec2) -> f32) {
    for i in 0..s.steps(24, 24, 18) {
        let p = Vec2::new(-62. + 15.6 * (i % 9) as f32, 10. + 15. * (i / 9) as f32);
        if (p.x - 0.4).abs() < 9. || plaza(p) > 0.98 {
            continue;
        }
        hut(s, [p.x, p.y, 8., 5.6], g, 2.4);
    }
    // The church. It got here on somebody's back, a bit at a time.
    s.block(LIME, [0., 14., 8., 15.], g - 0.4, g + 5.);
    s.placed(Vec2::new(0., 14.), 0.5 * PI, |s| {
        s.ridged(THATCH, [0., 0., 17., 10.], g + 4.9, 4.)
    });
    pane(s, OAK, Vec3::new(0., g, 21.5), Vec2::Y, [2., 3.]);
    s.block(OAK, [0., 28., 0.24, 0.24], g - 0.3, g + 4.6);
    s.block(OAK, [0., 28., 2., 0.24], g + 3.3, g + 3.54);
    folk(
        s,
        &[
            (-18., -16.),
            (-22., -15.),
            (-19., -10.),
            (4., 32.),
            (6., 34.),
            (-8., 30.),
        ],
        y,
    );
}

fn gold_train(s: &mut Site, g: f32) {
    for z in [-0.5, 0.5] {
        s.rod(
            SOOT,
            Vec3::new(-120., g + 0.24, 40. + z),
            Vec3::new(130., g + 0.24, 40. + z),
            0.07,
        );
    }
    for i in 0..s.steps(120, 60, 0) {
        let x = -120. + 250. * i as f32 / 120.;
        s.block(OAK, [x, 40., 0.4, 1.9], g - 0.2, g + 0.16);
    }
    engine(s, [14., 40.], 0., g + 0.2, false);
    for i in 0..4 {
        let x = 7. - 4.6 * i as f32;
        s.taper(
            [112, 92, 72],
            [x, 40., 3., 1.4],
            g + 0.6,
            g + 1.9,
            [3.6, 2.],
        );
        s.boulder([152, 142, 126], Vec2::new(x, 40.), g + 1.8, 0.9);
    }
    // The stamp mill: five iron feet that won't sit still. You can hear it in the next country.
    s.block([142, 122, 98], [-18., 6., 22., 14.], g - 0.4, g + 8.);
    s.ridged([152, 156, 152], [-18., 6., 24., 16.], g + 7.9, 3.6);
    s.post(
        [122, 86, 70],
        Vec2::new(-32., 2.),
        &[(1.1, g - 0.4), (0.8, g + 17.)],
        10,
    );
    for i in 0..5 {
        s.boulder(
            [112, 106, 102],
            Vec2::new(-32.6 - 1.6 * i as f32, 2.),
            g + 18. + 1.7 * i as f32,
            1.2 + 0.3 * i as f32,
        );
    }
    for i in 0..8 {
        cottage(
            s,
            [[202, 192, 166], [152, 156, 152]],
            [
                10. + 14. * (i % 4) as f32,
                8. + 14. * (i / 4) as f32,
                9.,
                6.,
            ],
            g + 0.4,
            2.8,
        );
    }
    folk(
        s,
        &[
            (12., 43.),
            (16., 44.),
            (-20., 16.),
            (-16., -8.),
            (-24., -10.),
            (20., 34.),
        ],
        g,
    );
}

/// The firs at El Rosario, where the butterflies go to sleep. They're all on the same trees, holding on.
pub(super) fn monarchs(s: &mut Site) {
    let phase = s.phase.unwrap_or("rope");
    let half = [150., 130.];
    let high = |p: Vec2| 1. + 46. * ease(100., -120., p.y) + 1.6 * wobble(p, 0.06, 0.07);
    let path = [
        (-120., 60., 1.4),
        (-30., 46., 1.4),
        (10., 26., 1.4),
        (34., 10., 1.6),
    ];
    let walk = phase == "rope";
    ground(s, half, [106, 92], high, |p, _, _| {
        if walk && along(p, &path) < 0.6 {
            return [182, 156, 122];
        }
        let c = mix(
            [122, 132, 76],
            [146, 122, 86],
            0.5 + 0.5 * wobble(p, 0.1, 0.12),
        );
        // The ones that have let go. It's got too cold to hold on.
        mix(
            c,
            [216, 126, 46],
            0.8 - 0.05 * (p - Vec2::new(0., -4.)).length() + 0.3 * wobble(p, 0.7, 0.8),
        )
    });
    let hi = |p: Vec2| high(p) + LOW - 0.4;
    let few = walk;
    for i in 0..s.steps(300, 220, 130) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 811) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.83 || along(p, &path) < 4. {
            continue;
        }
        let y = hi(p);
        let h = 17. + if i < 130 { 9. } else { 5. } * odd(i + 1611);
        s.post(
            [126, 106, 88],
            p,
            &[(0.42, y - 0.4), (0.26, y + 0.6 * h)],
            6,
        );
        let near = (p - Vec2::new(0., -4.)).length();
        let sleepy = near < if few { 26. } else { 44. };
        // Grey-green, and then you go closer, and it's breathing.
        for (k, (a, b, r)) in [(0.26, 0.6, 3.1), (0.48, 0.82, 2.4), (0.7, 1., 1.5)]
            .into_iter()
            .enumerate()
        {
            let green = tone([72, 102, 72], (18. * odd(i + k + 2411)) as i32 - 9);
            let c = if sleepy {
                mix(green, [206, 118, 46], 0.62 + 0.3 * odd(3 * i + k + 3011))
            } else {
                green
            };
            s.post(
                c,
                p,
                &[
                    (r, y + a * h),
                    (0.55 * r, y + 0.5 * (a + b) * h),
                    (0.1, y + b * h),
                ],
                7,
            );
        }
        if sleepy && s.near() {
            for k in 0..3 {
                let v = 1.9 * Vec2::from_angle(2.1 * k as f32 + i as f32);
                let top = y + (0.5 - 0.07 * k as f32) * h;
                s.taper(
                    [226, 132, 42],
                    [p.x + v.x, p.y + v.y, 0.3, 0.3],
                    top - 2.6,
                    top,
                    [1., 1.],
                );
            }
        }
    }
    let air = if few { 60 } else { 150 };
    if s.near() {
        for i in 0..air {
            let p = Vec2::new(-50. + 100. * odd(i + 5), -40. + 80. * odd(i + 205));
            let y = hi(p) + 1.5 + 18. * odd(i + 405);
            let t = 6. * odd(i + 605);
            s.placed(p, t, |s| {
                for z in [-0.17, 0.17] {
                    s.block([236, 142, 42], [0., z, 0.3, 0.26], y, y + 0.05);
                }
                s.block([38, 34, 34], [0., 0., 0.4, 0.07], y - 0.02, y + 0.08);
            });
        }
    }
    match phase {
        "found" => {
            // They'd been looking for this for thirty-eight years. She's sitting down.
            for (x, z) in [(6., 24.), (8., 25.), (12., 27.)] {
                folk(s, &[(x, z)], hi(Vec2::new(x, z)));
            }
        }
        "rope" => {
            for i in 0..9 {
                let t = i as f32 / 8.;
                let p = Vec2::new(-30. + 64. * t, 42. - 34. * t);
                let q = Vec2::new(-22. + 64. * t, 37.8 - 34. * t);
                s.block(OAK, [p.x, p.y, 0.16, 0.16], hi(p) - 0.4, hi(p) + 1.1);
                if i < 8 {
                    s.rod(
                        [226, 212, 172],
                        point(p, hi(p) + 0.9),
                        point(q, hi(q) + 0.9),
                        0.04,
                    );
                }
            }
            for i in 0..7 {
                let t = 0.12 + 0.11 * i as f32;
                let p = Vec2::new(-30. + 64. * t, 46. - 34. * t);
                folk(s, &[(p.x, p.y)], hi(p));
            }
        }
        "wood" => {
            for (x, z) in [(-60., 58.), (-52., 60.), (-44., 57.)] {
                let p = Vec2::new(x, z);
                hut(s, [x, z, 5.6, 4.4], hi(p), 2.1);
            }
            folk(s, &[(-48., 64.), (-54., 66.)], hi(Vec2::new(-50., 65.)));
        }
        _ => {}
    }
}
