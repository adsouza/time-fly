//! The wet ones: a boat, a cathedral on a volcano, and some grapes on another volcano.
use super::*;

/// A rabelo, on the Douro. Rabelo means little tail. It's not a little tail, it's a tree.
pub(super) fn rabelo(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [92, 66, 48];
    let sail: Colour = if phase == "race" {
        [236, 226, 206]
    } else {
        [206, 172, 122]
    };
    let boats: &[(f32, f32)] = if phase == "race" {
        &[(0., 0.), (-22., 13.), (12., -14.)]
    } else {
        &[(0., 0.)]
    };
    for (b, &(bx, bz)) in boats.iter().enumerate() {
        s.placed(Vec2::new(bx, bz), 0.06 * b as f32, |s| {
            // Flat underneath, so it can go over a stone and only complain a bit. The sharp end's at +x.
            let n = s.steps(12, 8, 5);
            for k in 0..n {
                let [a, d] = [k, k + 1].map(|j| 2. * j as f32 / n as f32 - 1.);
                let half = |t: f32| 2.4 * (1. - t.abs().powi(3)).max(0.02);
                let rise = 1.1 + 1.5 * (0.5 * (a + d)).powi(4);
                s.polygon(
                    c,
                    &[
                        Vec2::new(9.5 * a, -half(a)),
                        Vec2::new(9.5 * a, half(a)),
                        Vec2::new(9.5 * d, half(d)),
                        Vec2::new(9.5 * d, -half(d)),
                    ],
                    0.2 + 0.9 * (0.5 * (a + d)).powi(4),
                    rise,
                );
            }
            // The pipes. A pipe's a barrel. It's five hundred and fifty litres, and there's a hundred if you're brave.
            for i in 0..8 {
                for j in 0..3 {
                    let (x, z) = (-3.4 + 1.2 * i as f32, 1.1 * (j as f32 - 1.));
                    s.beam(
                        [146, 102, 66],
                        Vec3::new(x - 0.5, 1.5, z),
                        Vec3::new(x + 0.5, 1.5, z),
                        0.5,
                    );
                    if j < 2 && i < 7 {
                        s.beam(
                            [136, 92, 60],
                            Vec3::new(x + 0.1, 2.3, z + 0.55),
                            Vec3::new(x + 1., 2.3, z + 0.55),
                            0.48,
                        );
                    }
                }
            }
            // He's on a high chair, so he can see over the wine. If it's going too fast he takes his hat off and folds his arms, and that's steering.
            for (x, z) in [(-7.4, -1.1), (-7.4, 1.1), (-4.8, -1.3), (-4.8, 1.3)] {
                s.rod(c, Vec3::new(x, 1., z), Vec3::new(x, 4., z), 0.09);
            }
            s.block(tone(c, 20), [-6.1, 0., 3., 2.8], 4., 4.14);
            s.beam(
                tone(c, 14),
                Vec3::new(-5., 5.2, 0.),
                Vec3::new(-16., 0.4, 0.),
                0.14,
            );
            s.block(tone(c, 14), [-15.4, 0., 3., 0.12], -0.2, 1.2);
            folk(s, &[(-5.6, 0.7)], 4.14);
            s.rod(c, Vec3::new(1., 1., 0.), Vec3::new(1., 12.6, 0.), 0.13);
            s.beam(c, Vec3::new(1.2, 11.4, -4.), Vec3::new(1.2, 11.4, 4.), 0.1);
            let m = s.steps(6, 4, 2);
            for k in 0..m {
                // The sail's square, and it's fat, because it's got wind in.
                let [a, d] = [k, k + 1].map(|j| j as f32 / m as f32);
                let puff = |t: f32| 1.3 + 1.6 * (PI * t).sin();
                s.block(
                    sail,
                    [0.5 * (puff(a) + puff(d)), 0., 0.12, 7.6],
                    4.6 + 6.7 * a,
                    4.6 + 6.7 * d + 0.02,
                );
            }
            if phase == "race" {
                s.block(
                    [[172, 42, 52], [32, 62, 122], [42, 92, 62]][b],
                    [2.95, 0., 0.1, 3.],
                    7.,
                    8.4,
                );
            }
            for e in [-1., 1.] {
                s.rod(
                    tone(c, 30),
                    Vec3::new(1.2, 11.4, 3.9 * e),
                    Vec3::new(-4.8, 3.9, 1.3 * e),
                    0.04,
                );
            }
            folk(s, &[(6.6, 0.4), (7.4, -0.3), (5.8, -0.7)], 1.3);
        });
    }
    if phase == "rapids" {
        // There's the rocks. The Baron went in just here with a belt full of gold on. His friend had a big skirt, and she floated.
        for i in 0..s.steps(16, 11, 6) {
            let e = if i % 2 == 0 { 1. } else { -1. };
            let p = Vec2::new(-26. + 3.6 * i as f32, e * (6.4 + 7. * odd(i)));
            s.boulder([142, 132, 122], p, 0.1, 1.3 + 1.3 * odd(i + 5));
            s.post(
                [236, 240, 240],
                p + Vec2::new(-1.6, 0.),
                &[(1.9, 0.), (1.5, 0.24), (0., 0.4)],
                9,
            );
        }
    } else if phase == "oxen" {
        s.rod(
            [206, 192, 162],
            Vec3::new(8.6, 2.2, 0.),
            Vec3::new(30., 1.6, 17.),
            0.05,
        );
        s.block([176, 156, 116], [26., 20., 34., 6.], -2., 0.7);
        for k in 0..3 {
            for e in [-0.7, 0.7] {
                let (x, z) = (31. + 3.4 * k as f32, 18.4 + e);
                let ox: Colour = [172, 112, 66];
                s.block(ox, [x, z, 2.1, 0.8], 1.4, 2.5);
                s.block(ox, [x + 1.4, z, 0.7, 0.5], 1.8, 2.4);
                for (a, b) in [(-0.8, -0.26), (-0.8, 0.26), (0.8, -0.26), (0.8, 0.26)] {
                    s.rod(
                        ox,
                        Vec3::new(x + a, 0.7, z + b),
                        Vec3::new(x + a, 1.5, z + b),
                        0.1,
                    );
                }
                for h in [-1., 1.] {
                    s.rod(
                        WHITE,
                        Vec3::new(x + 1.5, 2.4, z),
                        Vec3::new(x + 1.8, 2.9, z + 0.4 * h),
                        0.04,
                    );
                }
            }
        }
        folk(s, &[(29., 20.), (41., 20.)], 0.7);
    }
}

/// The Sé, Angra. It was an earthquake, and they'd nearly mended it. Then a tower fell off. Then it was on fire.
pub(super) fn angra(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block(FLAGS, [0., 0., 92., 62.], 0., 0.62);
    let quake = phase == "quake";
    // Sixty-six and three-quarter metres, with the front at -x.
    let (l, w) = (60., 30.);
    let hi = 13.;
    s.block(WHITE, [3., 0., l, 14.], 0., hi + 3.);
    for e in [-1., 1.] {
        s.block(WHITE, [3., 11. * e, l, 8.], 0., hi - 3.);
        s.block(
            tone(TILE, -6),
            [3., 11. * e, l + 0.4, 8.4],
            hi - 3.,
            hi - 2.4,
        );
        for t in along(l - 8., 6) {
            s.block(BASALT, [3. + t, 15.1 * e, 1., 0.5], 0., hi - 3.2);
            s.light(
                DARK,
                Vec3::new(7.4 + t, 4., 15.04 * e),
                Vec2::new(0., e),
                [1.4, 3.4],
                true,
            );
        }
    }
    if quake {
        for i in 0..5 {
            // You can see the sky from in the pews.
            let x = -20. + 11. * i as f32;
            s.placed(Vec2::new(x, 0.), 0., |s| {
                s.gabled(OAK, [0., 0., 0.4, 14.], [16., 19.4])
            });
        }
        s.ridged(TILE, [22., 0., 22., 14.6], 16., 3.4);
    } else {
        s.ridged(TILE, [3., 0., l + 0.6, 14.6], 16., 3.4);
    }
    let f = -29.;
    s.block(WHITE, [f, 0., 4., 16.], 0., 18.);
    s.block(BASALT, [f - 2.06, 0., 0.3, 16.4], 11., 11.7);
    s.gabled(WHITE, [f, 0., 4., 12.], [18., 22.]);
    s.post(WHITE, Vec2::new(f - 2.1, 0.), &[(0.1, 14.), (0.1, 14.1)], 5);
    for (k, x) in [-4.4, 0., 4.4].into_iter().enumerate() {
        s.light(
            BASALT,
            Vec3::new(f - 2.06, y, x),
            Vec2::NEG_X,
            [2.9, if k == 1 { 5.8 } else { 4.8 }],
            true,
        );
        s.light(
            OAK,
            Vec3::new(f - 2.1, y, x),
            Vec2::NEG_X,
            [2.1, if k == 1 { 5.2 } else { 4.2 }],
            true,
        );
    }
    s.boulder([232, 232, 226], Vec2::new(f - 1.7, 0.), 19., 1.);
    for e in [-1., 1.] {
        let p = Vec2::new(f, 12.4 * e);
        let gone = quake && e > 0.;
        let tall = if gone { 9. } else { 22. };
        s.block(WHITE, [p.x, p.y, 8., 8.], 0., tall);
        for (a, b) in [(-3.7, -3.7), (-3.7, 3.7), (3.7, -3.7), (3.7, 3.7)] {
            s.block(BASALT, [p.x + a, p.y + b, 0.9, 0.9], 0., tall + 0.02);
        }
        if gone {
            for i in 0..s.steps(18, 12, 6) {
                s.block(
                    [WHITE, BASALT, tone(TILE, 0)][i % 3],
                    [f - 8. + 7. * odd(i), 9. + 10. * odd(i + 20), 1.1, 0.9],
                    0.,
                    0.9 + 1. * odd(i + 40),
                );
            }
            continue;
        }
        s.block(BASALT, [p.x, p.y, 8.5, 8.5], 14.6, 15.2);
        s.block(BASALT, [p.x, p.y, 8.5, 8.5], 21.4, 22.);
        for v in WAYS {
            s.light(DARK, point(p + 4.04 * v, 16.), v, [2., 4.4], true);
        }
        // Blue and white zigzags on the pointy bits. It looks as if they've been knitted.
        s.taper([232, 232, 228], [p.x, p.y, 7.4, 7.4], 22., 29., [0.3, 0.3]);
        for k in 0..3 {
            let t = 0.18 + 0.26 * k as f32;
            let q = 7.4 - 7.1 * t + 0.16;
            s.taper(
                [72, 102, 152],
                [p.x, p.y, q, q],
                22. + 7. * t,
                22.7 + 7. * t,
                [q - 0.7, q - 0.7],
            );
        }
        s.post(BASALT, p, &[(0.12, 29.), (0., 31.4)], 5);
    }
    if quake {
        for (x, z) in [(-40., -6.), (-42., -4.), (-41., 18.), (-39., 2.)] {
            folk(s, &[(x, z)], y);
        }
        s.block([222, 186, 62], [-42., -20., 5., 2.4], y + 0.6, y + 2.6);
        for (x, z) in [(-30., -24.), (-10., 25.), (12., -25.)] {
            s.post(
                [206, 202, 186],
                Vec2::new(x, z),
                &[(2.4, 0.6), (2.2, 1.8), (0., 3.6)],
                4,
            );
        }
    } else {
        folk(s, &[(-37., 2.), (-39., -3.), (-38., 5.), (-41., 0.)], y);
    }
    climb(s, BASALT, [f - 4., 0., 3.6, 18.], [0.6, 1.2], Vec2::X, 4);
    for (i, z) in [-26., 26.].into_iter().enumerate() {
        house(
            s,
            [[236, 206, 122], [202, 222, 226]][i],
            [22., z, 14., 8.],
            6.2,
            2.,
            &[1.4, 4.],
        );
    }
    let _ = w;
}

/// The vineyards of Pico. They've got no soil and it's always windy, so they've grown wine. It's what they'd got.
pub(super) fn pico(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([72, 68, 66], [0., 0., 104., 84.], 0., 0.62);
    let dead = phase == "blight";
    // Little rooms with no roof, and a vine or two in each. If you put the walls end to end, it's further than you'd want to go.
    let (nx, nz) = (s.steps(17, 12, 7), s.steps(13, 9, 5));
    let (dx, dz) = (100. / nx as f32, 80. / nz as f32);
    let clear = |p: Vec2| p.length() > 9. && (p.y + 22.).abs() > 2.6;
    for i in 0..=nx {
        for j in 0..=nz {
            let p = Vec2::new(-50. + dx * i as f32, -40. + dz * j as f32);
            let h = 1.7 + 0.35 * odd(i * 13 + j);
            // There's a gap at a different end each time, so the wind gets lost.
            if i < nx && clear(p + Vec2::new(0.5 * dx, 0.)) {
                s.block(
                    tone(BASALT, (8. * odd(i + 5 * j)) as i32),
                    [p.x + 0.5 * dx, p.y, dx, 0.6],
                    0.,
                    h,
                );
            }
            if j < nz && clear(p + Vec2::new(0., 0.5 * dz)) {
                let e = if (i + j) % 2 == 0 { 0.5 } else { -0.5 };
                s.block(
                    BASALT,
                    [p.x, p.y + 0.5 * dz + e, 0.6, dz - 1.2],
                    0.,
                    h - 0.1,
                );
            }
            let q = p + 0.5 * Vec2::new(dx, dz);
            if i < nx && j < nz && clear(q) {
                if dead {
                    s.beam(
                        [112, 96, 82],
                        point(q, 0.6),
                        point(q + Vec2::new(1., 0.4), 1.1),
                        0.09,
                    );
                } else {
                    s.boulder(
                        tone([112, 146, 62], (12. * odd(i + j * 7)) as i32 - 6),
                        q,
                        0.8,
                        1.1 + 0.3 * odd(i * 3 + j),
                    );
                }
            }
        }
    }
    // The cart road. They went over the same rock so many times there's a slot in it.
    for e in [-0.7, 0.7] {
        s.beam(
            [42, 40, 42],
            Vec3::new(-51., 0.66, -22. + e),
            Vec3::new(51., 0.66, -22. + e),
            0.1,
        );
    }
    // The mill. It's red, and it's got a round bottom that stays and a wooden top that turns.
    s.post(
        BASALT,
        Vec2::ZERO,
        &[(3.7, 0.), (3.2, 4.4)],
        s.steps(16, 12, 8),
    );
    let red: Colour = [192, 52, 44];
    s.post(
        red,
        Vec2::ZERO,
        &[(2.6, 4.4), (2.3, 7.6), (2.5, 7.7), (0., 10.2)],
        10,
    );
    s.light(
        WHITE,
        Vec3::new(-3.6, y + 0.4, 0.),
        Vec2::NEG_X,
        [1., 2.],
        true,
    );
    s.square_pane(WHITE, Vec3::new(-2.56, 5.4, 0.), Vec2::NEG_X, [0.9, 0.9]);
    let hub = Vec3::new(-3.4, 7.9, 0.);
    s.beam(OAK, Vec3::new(0., 7.9, 0.), hub, 0.18);
    for k in 0..4 {
        let v = Vec2::from_angle(0.4 + 0.5 * PI * k as f32);
        let end = hub + 5.4 * Vec3::new(0., v.y, v.x);
        s.beam(WHITE, hub, end, 0.08);
        let w = Vec3::new(0., v.x, -v.y);
        for t in [0.4, 0.55, 0.7, 0.85, 1.] {
            let a = hub.lerp(end, t);
            s.rod(WHITE, a, a + 1.1 * w, 0.05);
        }
        s.rod(WHITE, hub.lerp(end, 0.4) + 1.1 * w, end + 1.1 * w, 0.05);
    }
    match phase {
        "tsar" => {
            for i in 0..5 {
                s.beam(
                    [146, 102, 66],
                    Vec3::new(8. + 1.6 * i as f32, 1.2, -20.4),
                    Vec3::new(8. + 1.6 * i as f32, 1.2, -19.4),
                    0.55,
                );
            }
            folk(s, &[(7., -21.), (17., -21.), (-7., 3.)], y);
        }
        "blight" => folk(s, &[(-7., 2.), (-6.4, 3.)], y),
        _ => folk(s, &[(-8., -3.), (-7., -4.), (12., -22.), (14., -21.6)], y),
    }
}
