//! The insides, and two sorts of house you'd have to bend down for.
use super::*;

/// A row of stalactites along the line from `a` to `b`, hanging from `y`.
fn drips(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], y: f32, long: f32, n: usize) {
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + Vec2::new(0., 0.8 * odd(i + 60) - 0.4);
        let h = long * (0.3 + 0.7 * odd(i + 5));
        s.post(
            tone(c, (18. * odd(i)) as i32 - 9),
            p,
            &[
                (0., y - h),
                (0.16 + 0.03 * h, y - 0.3 * h),
                (0.3 + 0.05 * h, y + 0.1),
            ],
            6,
        );
    }
}

/// The Cerkvenik Bridge, in the Škocjan Caves. There's a river down there, and it goes in and it doesn't come out till Italy.
pub(super) fn skocjan(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [172, 160, 140];
    // They've cut it down the middle for you, at +z, or you'd need a torch. It really goes on for two miles.
    let (half, deck, roof) = (15., 32., 66.);
    s.block(tone(c, -22), [0., 0., 92., 46.], 0., 1.);
    let n = s.steps(12, 9, 5);
    for e in [-1., 1.] {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| roof * k as f32 / n as f32);
            let t = (i as f32 + 0.5) / n as f32;
            let inner = half * (0.72 + 0.5 * (PI * t).sin()) + 1.6 * odd(i + 3) - 3.;
            s.block(
                tone(c, (22. * odd(i + 8)) as i32 - 11),
                [0.5 * e * (46. + inner), 0., 46. - inner, 46. - 3. * odd(i)],
                a,
                b + 0.03,
            );
        }
    }
    s.block(c, [0., 0., 92., 46.], roof, roof + 5.);
    s.block(TURF, [0., 0., 90., 45.], roof + 5., roof + 5.8);
    s.block(tone(c, -26), [0., -21.6, 40., 2.6], 1., roof);
    drips(
        s,
        [206, 196, 172],
        [Vec2::new(-15., -8.), Vec2::new(15., -8.)],
        roof,
        9.,
        s.steps(18, 12, 5),
    );
    drips(
        s,
        [206, 196, 172],
        [Vec2::new(-13., 8.), Vec2::new(14., 9.)],
        roof,
        7.,
        s.steps(14, 9, 4),
    );
    let flood = phase == "flood";
    let water = if flood { 26. } else { 2.6 };
    s.block(
        if flood {
            [122, 112, 86]
        } else {
            [66, 106, 112]
        },
        [0., 0., 34., 45.4],
        1.,
        water,
    );
    if !flood {
        for i in 0..s.steps(12, 8, 4) {
            s.boulder(
                tone(c, -16),
                Vec2::new(-8. + 16. * odd(i), -19. + 38. * odd(i + 12)),
                2.2,
                0.9 + odd(i + 24),
            );
        }
    }
    if phase == "ledge" {
        // This is how they did it first: holes for your fingers, cut in the wall, and a candle in your teeth.
        for i in 0..6 {
            let z = -14. + 5. * i as f32;
            s.block(
                tone(c, -14),
                [-11.6, z, 2.4, 5.2],
                24. + 0.6 * i as f32,
                24.5 + 0.6 * i as f32,
            );
        }
        folk(s, &[(-10.9, -6.)], 25.1);
        folk(s, &[(-10.9, 0.)], 26.3);
        folk(s, &[(-10.9, 6.)], 26.9);
        for (z, h) in [(-6., 26.9), (0., 28.1), (6., 28.7)] {
            s.post(
                [252, 206, 102],
                Vec2::new(-10.6, z),
                &[(0.14, h), (0., h + 0.5)],
                5,
            );
        }
    } else {
        s.block([152, 150, 146], [0., 0., 40., 2.2], deck - 0.7, deck);
        for e in [-1.05, 1.05] {
            s.beam(
                [206, 206, 200],
                Vec3::new(-20., deck + 1.1, e),
                Vec3::new(20., deck + 1.1, e),
                0.05,
            );
            for x in along(38., s.steps(26, 16, 6)) {
                s.rod(
                    [206, 206, 200],
                    Vec3::new(x, deck, e),
                    Vec3::new(x, deck + 1.1, e),
                    0.035,
                );
            }
        }
        for e in [-1., 1.] {
            for i in 0..s.steps(9, 6, 3) {
                let z = 2. + 2.2 * i as f32;
                s.boulder(
                    [252, 216, 132],
                    Vec2::new(14. * e, z),
                    deck + 1. + 0.5 * i as f32,
                    0.2,
                );
            }
        }
        folk(s, &[(-7., 0.2), (-5., -0.3), (1., 0.3), (6., -0.2)], deck);
    }
}

/// The big hall in the Baradla. A thousand people can sit in it, and be quiet. It's got the best stalagmite, and it did it a drop at a time.
pub(super) fn baradla(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    let c: Colour = [196, 166, 132];
    s.block([126, 146, 86], [0., -8., 84., 60.], 0., 0.62);
    s.block(tone(c, -20), [0., 0., 52., 34.], 0., y);
    for e in [-1., 1.] {
        for i in 0..s.steps(5, 4, 2) {
            let n = s.steps(5, 4, 2) as f32;
            let [a, b] = [i as f32, i as f32 + 1.].map(|k| 21. * k / n);
            s.block(
                tone(c, (20. * odd(i + 4)) as i32 - 14),
                [e * (31. - 0.35 * a), -1., 14. + 0.7 * a, 36. - 0.2 * a],
                a,
                b + 0.02,
            );
        }
    }
    s.block(tone(c, -24), [0., -19., 58., 6.], 0., 21.);
    s.block(tone(c, -6), [0., -1., 66., 36.], 21., 24.);
    s.block(TURF, [0., -2., 70., 38.], 24., 24.7);
    drips(
        s,
        [226, 206, 176],
        [Vec2::new(-22., -10.), Vec2::new(22., -10.)],
        21.,
        8.,
        s.steps(26, 17, 7),
    );
    drips(
        s,
        [226, 206, 176],
        [Vec2::new(-20., -2.), Vec2::new(22., -1.)],
        21.,
        6.,
        s.steps(20, 13, 5),
    );
    // This one's called the Observatory. You could put a house in it, but it'd get dripped on.
    let p = Vec2::new(-13., -9.);
    let n = s.steps(9, 7, 4);
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|j| j as f32 / n as f32);
        let r = 3.4 * (1. - 0.72 * a) + 0.4 * (k % 2) as f32;
        s.post(
            tone([232, 212, 182], if k % 2 == 0 { 0 } else { -14 }),
            p,
            &[(r, y + 17. * a), (r * 0.8, y + 17. * b)],
            s.steps(11, 8, 6),
        );
    }
    for i in 0..s.steps(14, 9, 4) {
        let q = Vec2::new(-20. + 42. * odd(i), -14. + 3. * odd(i + 14));
        s.post(
            tone([226, 206, 176], (18. * odd(i)) as i32 - 9),
            q,
            &[
                (0.8, 0.5),
                (0.4, y + 1.6 + 3. * odd(i + 28)),
                (0., y + 2.4 + 4. * odd(i + 28)),
            ],
            7,
        );
    }
    match phase {
        "stone" => {
            s.post(
                [238, 136, 48],
                Vec2::new(4., 4.),
                &[(0.6, y), (0.34, y + 0.9), (0., y + 1.6)],
                7,
            );
            folk(s, &[(2.4, 4.6), (5.6, 4.8), (4., 6.), (9., 8.)], y);
            for i in 0..5 {
                s.post(
                    [152, 92, 66],
                    Vec2::new(8. + 0.9 * i as f32, 1.),
                    &[(0.2, y), (0.36, y + 0.4), (0.24, y + 0.7)],
                    8,
                );
            }
        }
        "vass" => {
            folk(s, &[(4., 6.), (6., 3.), (14., -2.)], y);
            for (x, z) in [(4.4, 6.), (6.4, 3.), (14.4, -2.)] {
                s.boulder([252, 206, 102], Vec2::new(x, z), y + 1.3, 0.16);
            }
            s.beam(
                [206, 192, 162],
                Vec3::new(4., y + 1., 6.),
                Vec3::new(14., y + 1., -2.),
                0.03,
            );
        }
        _ => {
            // It's a concert. You mustn't clap till the drips have finished.
            s.block([112, 86, 66], [12., -8., 9., 5.], 0., y + 0.7);
            for i in 0..4 {
                let x = 9. + 2. * i as f32;
                folk(s, &[(x, -8.)], y + 0.7);
                s.block([152, 86, 46], [x + 0.35, -7.6, 0.4, 0.16], y + 1.1, y + 1.9);
            }
            for j in 0..s.steps(6, 5, 3) {
                for i in 0..s.steps(12, 8, 4) {
                    let q = Vec2::new(
                        -10. + 28. * (i as f32 + 0.5) / s.steps(12, 8, 4) as f32,
                        -2. + 3. * j as f32,
                    );
                    s.block([142, 62, 56], [q.x, q.y, 0.7, 0.6], y, y + 0.5);
                    folk(s, &[(q.x, q.y)], y + 0.02);
                }
            }
        }
    }
    for i in 0..5 {
        aloft(
            s,
            Vec2::new(-28. + 14. * i as f32, -8. - 5. * odd(i)),
            24.7,
            7. + 3. * odd(i + 2),
            i,
        );
    }
}

/// Vjetrenica, the windy cave. It breathes out all summer, and in winter it breathes in. Nobody's found its mouth. This is its nose.
pub(super) fn wind(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [206, 200, 186];
    s.block([172, 166, 122], [0., 6., 66., 46.], 0., 0.62);
    for i in 0..s.steps(11, 8, 4) {
        let n = s.steps(11, 8, 4) as f32;
        let x = -30. + 60. * (i as f32 + 0.5) / n;
        if (x.abs()) > 4.4 {
            s.block(
                tone(c, (22. * odd(i)) as i32 - 11),
                [x, -14., 60. / n + 0.04, 18. - 4. * odd(i + 5)],
                0.,
                9. + 3. * odd(i + 9),
            );
        }
    }
    s.block(tone(c, 6), [0., -15., 11.6, 15.], 5.2, 11.);
    s.block([42, 38, 40], [0., -15., 11., 10.], 0., 5.2);
    for e in [-1., 1.] {
        s.taper(c, [4.9 * e, -8.6, 2.4, 3.6], 0., 5.4, [4., 3.6]);
    }
    s.block(TURF, [0., -16., 56., 10.], 9., 9.4);
    // You can't see it, but it takes your hat. That's how you can see it.
    if s.near() {
        for i in 0..7 {
            let p = Vec3::new(
                -2.4 + 0.8 * i as f32,
                y + 0.8 + 2.4 * odd(i),
                -5. + 9. * odd(i + 7),
            );
            s.beam([232, 240, 244], p, p + Vec3::new(0.2, 0.2, 2.6), 0.025);
        }
    }
    s.post(
        [92, 66, 52],
        Vec2::new(1.4, 7.),
        &[
            (0.32, y + 2.3),
            (0.32, y + 2.34),
            (0.16, y + 2.36),
            (0.14, y + 2.6),
        ],
        9,
    );
    if phase == "roman" {
        folk(s, &[(1., 3.4), (-3., 5.), (-4., 6.)], y);
        for i in 0..4 {
            sheep(s, Vec2::new(-14. + 3. * i as f32, 9. + 3. * odd(i)), y);
        }
    } else {
        s.block([152, 156, 160], [0., -8.4, 6.2, 0.1], y, y + 0.1);
        for x in along(6., 9) {
            s.rod(
                [92, 96, 102],
                Vec3::new(x, y, -8.4),
                Vec3::new(x, 5., -8.4),
                0.05,
            );
        }
        s.block(c, [15., 6., 9., 6.], 0., 4.);
        s.ridged([176, 122, 86], [15., 6., 9.8, 6.8], 4., 2.);
        folk(s, &[(1., 3.4), (-2., 4.4), (-3.4, 5.), (8., 9.)], y);
    }
    for i in 0..5 {
        s.boulder(
            [92, 116, 76],
            Vec2::new(-26. + 12. * i as f32, 20. + 5. * odd(i)),
            1.,
            1.3 + 0.6 * odd(i),
        );
    }
}

/// The Cave of King Tiberius. The hill's made of plaster, and it sparkles. He was told he'd be killed by lightning, so he lived in a hole.
pub(super) fn tiberio(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [206, 206, 200];
    s.block([142, 152, 96], [0., 8., 76., 46.], 0., 0.62);
    // It's layers, thick ones, all leaning. Each one's a sea that dried up. It did it sixteen times.
    let n = s.steps(12, 9, 5);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| 30. * k as f32 / n as f32);
        let w = 32. - 0.5 * a;
        for e in [-1., 1.] {
            s.block(
                tone(c, if i % 2 == 0 { 4 } else { -26 }),
                [e * (4. + 0.5 * w), -15. - 0.24 * a, w, 18.],
                a,
                b + 0.02,
            );
        }
        if a >= 13. {
            s.block(
                tone(c, if i % 2 == 0 { 4 } else { -26 }),
                [0., -15. - 0.24 * a, 8.2, 18.],
                a,
                b + 0.02,
            );
        } else if a < 5. {
            s.block(tone(c, -12), [0., -15., 8.2, 17.6], a, b.min(6.) + 0.02);
        }
    }
    s.block([52, 48, 50], [0., -20., 8.2, 7.], 5., 14.);
    for i in 0..s.steps(20, 13, 5) {
        s.boulder(
            [246, 246, 250],
            Vec2::new(-26. + 52. * odd(i), -5.7),
            2. + 24. * odd(i + 20),
            0.2,
        );
    }
    climb(
        s,
        [152, 146, 136],
        [0., -2.4, 3., 7.],
        [0.6, 5.6],
        Vec2::NEG_Y,
        14,
    );
    let top = 6.1;
    match phase {
        "cult" => {
            // They left the water little cups. Tiny ones. It wasn't thirsty, it was polite.
            for i in 0..8 {
                s.post(
                    [152, 92, 66],
                    Vec2::new(-2. + 0.55 * i as f32, -7.),
                    &[(0.07, top), (0.13, top + 0.2)],
                    7,
                );
            }
            folk(s, &[(-1., -8.), (1.4, -8.4)], top);
            folk(s, &[(4., 6.), (5., 7.)], y);
        }
        "front" => {
            // There's a war, and it's stuck at the river. So there's nine families in here, and a cow.
            folk(
                s,
                &[(-2., -8.), (0., -9.), (2., -8.), (-1., -7.), (2.8, -10.)],
                top,
            );
            s.post(
                [238, 136, 48],
                Vec2::new(0.4, -7.8),
                &[(0.3, top), (0., top + 0.8)],
                6,
            );
            s.rod(
                [206, 200, 186],
                Vec3::new(-3.8, top + 2.2, -7.),
                Vec3::new(3.8, top + 2.2, -7.),
                0.03,
            );
            for i in 0..5 {
                s.block(
                    [[232, 230, 224], [142, 166, 196], [172, 132, 112]][i % 3],
                    [-2.8 + 1.4 * i as f32, -7., 1., 0.05],
                    top + 1.2,
                    top + 2.2,
                );
            }
            s.block([206, 196, 176], [9., 1., 1.9, 0.7], y + 0.6, y + 1.5);
            s.block([206, 196, 176], [10.2, 1., 0.7, 0.4], y + 1.1, y + 1.6);
            for (a, b) in [(-0.8, -0.26), (-0.8, 0.26), (0.8, -0.26), (0.8, 0.26)] {
                s.rod(
                    [206, 196, 176],
                    Vec3::new(9. + a, y, 1. + b),
                    Vec3::new(9. + a, y + 0.7, 1. + b),
                    0.08,
                );
            }
        }
        _ => {
            for e in [-1.6, 1.6] {
                s.beam(
                    [172, 176, 180],
                    Vec3::new(e, 1.6, 1.),
                    Vec3::new(e, top + 1., -5.8),
                    0.05,
                );
            }
            folk(s, &[(-1., -8.), (1., -7.6)], top);
            folk(s, &[(4., 6.), (5., 7.), (-3., 8.)], y);
        }
    }
    for i in 0..5 {
        tree(
            s,
            Vec2::new(-32. + 15. * i as f32, 24.),
            7. + 3. * odd(i),
            i,
        );
    }
}

/// An orri, in the Madriu valley. There's no road, and there isn't going to be. If you want cheese you walk.
pub(super) fn madriu(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    let c: Colour = [152, 146, 138];
    s.block([126, 156, 86], [0., 0., 84., 62.], 0., y);
    // It's a stone igloo with a lawn on. The cheese lives at the back. He's got the front.
    for (i, (x, z, r)) in [(0., 0., 3.4), (-9., 4., 2.4)].into_iter().enumerate() {
        let n = s.steps(7, 5, 3);
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|j| j as f32 / n as f32);
            let w = |t: f32| r * (1. - 0.86 * t * t);
            s.post(
                tone(c, if (k + i) % 2 == 0 { 0 } else { -12 }),
                Vec2::new(x, z),
                &[
                    (w(a), y + 0.8 * r * a - 0.3),
                    (w(b) + 0.06, y + 0.8 * r * b),
                ],
                s.steps(14, 10, 7),
            );
        }
        s.boulder([112, 146, 76], Vec2::new(x, z), y + 0.6 * r, 0.62 * r);
        s.square_pane(DARK, Vec3::new(x, y, z + 0.99 * r), Vec2::Y, [0.8, 1.2]);
        s.block(tone(c, 10), [x, z + 0.94 * r, 1.5, 0.5], y + 1.2, y + 1.45);
    }
    let walls = [
        Vec2::new(4., -6.),
        Vec2::new(18., -8.),
        Vec2::new(22., 4.),
        Vec2::new(14., 10.),
        Vec2::new(5., 7.),
    ];
    for w in walls.windows(2) {
        s.girder(c, 0.8, point(w[0], y + 1.), point(w[1], y + 1.), [1.2, 1.2]);
    }
    let old = phase == "cheese" || phase == "forge";
    if old {
        for i in 0..s.steps(14, 10, 5) {
            sheep(s, Vec2::new(8. + 11. * odd(i), -5. + 11. * odd(i + 14)), y);
        }
        folk(s, &[(2., 5.), (10., 9.)], y);
        for i in 0..4 {
            s.post(
                [236, 216, 152],
                Vec2::new(-1.6 + 0.7 * i as f32, 5.),
                &[(0.3, y + 0.5), (0.3, y + 0.7)],
                9,
            );
        }
        s.block(OAK, [-0.5, 5., 3., 0.7], y + 0.4, y + 0.5);
        s.boulder([172, 170, 168], Vec2::new(0., 0.), y + 3.8, 0.7);
    } else {
        folk(s, &[(5., 13.), (6., 14.), (-3., 7.)], y);
        for i in 0..3 {
            let p = Vec2::new(12. + 3. * i as f32, 0. + 2. * odd(i));
            s.block([152, 112, 82], [p.x, p.y, 1.7, 0.5], y + 0.9, y + 1.5);
            s.block(
                [152, 112, 82],
                [p.x + 1.1, p.y, 0.6, 0.26],
                y + 0.5,
                y + 0.9,
            );
            for (a, b) in [(-0.7, -0.18), (-0.7, 0.18), (0.7, -0.18), (0.7, 0.18)] {
                s.rod(
                    [152, 112, 82],
                    point(p + Vec2::new(a, b), y),
                    point(p + Vec2::new(a, b), y + 1.),
                    0.07,
                );
            }
        }
    }
    let mut from = Vec3::new(-41., y + 0.12, -17.);
    for i in 1..=s.steps(12, 8, 4) {
        let t = i as f32 / s.steps(12, 8, 4) as f32;
        let to = Vec3::new(-41. + 82. * t, y + 0.12, -17. + 3. * (8. * t).sin());
        s.girder(POND, 2.4, from, to, [0.3, 0.3]);
        from = to;
    }
    for i in 0..s.steps(14, 10, 5) {
        let p = Vec2::new(-38. + 76. * odd(i), -23. - 6. * odd(i + 14));
        s.post(
            [66, 92, 66],
            p,
            &[
                (0.3, 0.4),
                (0.3, y + 1.4),
                (1.9, y + 1.6),
                (0., y + 8. + 3. * odd(i)),
            ],
            7,
        );
    }
    for i in 0..s.steps(12, 8, 4) {
        s.boulder(
            tone(c, -8),
            Vec2::new(-36. + 72. * odd(i + 4), 12. + 16. * odd(i + 40)),
            y,
            0.6 + 0.8 * odd(i + 9),
        );
    }
}

/// Laponia. You don't look after reindeer. You go where they're going, and pretend it was your idea.
pub(super) fn laponia(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let winter = phase == "winter";
    let y = 0.7;
    s.block(
        if winter { SNOW } else { [142, 146, 92] },
        [0., 0., 96., 74.],
        0.,
        y,
    );
    // The house has grass on. It's got a hole in the top, and a fire in the middle, and you sleep with your feet in.
    for (x, z, r) in [(-24., -8., 3.2), (-32., 4., 2.7)] {
        s.post(
            if winter { SNOW } else { [122, 142, 76] },
            Vec2::new(x, z),
            &[
                (r, 0.),
                (0.86 * r, y + 1.4),
                (0.4 * r, y + 3.),
                (0.24 * r, y + 3.3),
            ],
            s.steps(12, 9, 6),
        );
        for k in 0..6 {
            let v = Vec2::from_angle(TAU * k as f32 / 6.);
            s.rod(
                OAK,
                point(Vec2::new(x, z) + 0.3 * r * v, y + 2.8),
                point(Vec2::new(x, z) - 0.12 * r * v, y + 4.2),
                0.05,
            );
        }
        s.square_pane(OAK, Vec3::new(x + 0.96 * r, y, z), Vec2::X, [0.9, 1.5]);
        s.boulder([206, 206, 204], Vec2::new(x + 0.3, z), y + 5., 0.6);
    }
    // They keep the milk up a pole, because of the bears.
    s.rod(
        OAK,
        Vec3::new(-20., y, 6.),
        Vec3::new(-20., y + 2.6, 6.),
        0.16,
    );
    s.block(OAK, [-20., 6., 2.2, 1.8], y + 2.6, y + 4.);
    s.ridged([112, 142, 76], [-20., 6., 2.8, 2.4], y + 4., 0.8);
    if winter {
        for i in 0..s.steps(22, 15, 7) {
            deer(s, Vec2::new(-6. + 1.9 * i as f32, 12. + 7. * odd(i)), y, i);
        }
        s.block(OAK, [-10., 14., 2.6, 0.8], y + 0.1, y + 0.4);
        folk(s, &[(-9., 11.), (-14., 13.), (10., 24.)], y);
        for (x, z) in [(-9., 11.), (-14., 13.), (10., 24.)] {
            for e in [-0.12, 0.12] {
                s.beam(
                    [152, 106, 66],
                    Vec3::new(x - 1., y + 0.03, z + e),
                    Vec3::new(x + 1.1, y + 0.03, z + e),
                    0.04,
                );
            }
        }
    } else {
        // This is the fence. Everybody's reindeer go round and round in it, and you've got to find the ones with your ears. They've got a pattern cut in the ear.
        let p = Vec2::new(16., 6.);
        let n = s.steps(40, 26, 12);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let b = TAU * (i + 1) as f32 / n as f32;
            if (a - PI).abs() < 0.16 {
                continue;
            }
            let [q, w] = [a, b].map(|t| p + 17. * Vec2::from_angle(t));
            s.rod([152, 132, 112], point(q, y), point(q, y + 1.8), 0.08);
            for h in [0.5, 1.1, 1.7] {
                s.beam([162, 142, 122], point(q, y + h), point(w, y + h), 0.05);
            }
        }
        for i in 0..s.steps(34, 22, 9) {
            let a = TAU * odd(i + 71);
            deer(s, p + (6. + 8.4 * odd(i + 7)) * Vec2::from_angle(a), y, i);
        }
        folk(
            s,
            &[(16., 6.), (18., 8.), (13., 4.), (-3., 6.), (-4., 8.)],
            y,
        );
        s.beam(
            [232, 142, 52],
            Vec3::new(16.4, y + 1.2, 6.),
            Vec3::new(21., y + 1.2, 9.),
            0.03,
        );
    }
    for i in 0..s.steps(16, 11, 5) {
        let q = Vec2::new(-46. + 92. * odd(i), -24. - 10. * odd(i + 16));
        s.post([226, 224, 214], q, &[(0.13, 0.4), (0.08, y + 3.4)], 5);
        s.boulder(
            if winter {
                [206, 206, 210]
            } else {
                [152, 162, 72]
            },
            q,
            y + 3.6,
            1.2 + 0.5 * odd(i),
        );
    }
}
