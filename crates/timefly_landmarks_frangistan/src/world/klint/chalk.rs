//! The soft ones. They fall off, and that's how you find things.
use super::*;

/// Durdle Door. It's a door, and there's sea in it. It's a dragon having a drink, if you go along a bit.
pub(super) fn durdle(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [214, 200, 168];
    let y = 1.2;
    s.block([222, 202, 158], [0., -22., 110., 16.], -34., y);
    scarp(
        s,
        CHALK,
        [0., -42., 110., 26.],
        [-34., 52.],
        s.steps(14, 10, 5),
    );
    // The neck goes out from the land, and then along, and then it puts its nose in. +x is its nose.
    let n = s.steps(9, 7, 4);
    for i in 0..n {
        let t = i as f32 / n as f32;
        s.block(
            tone(c, (18. * odd(i)) as i32 - 9),
            [
                -22. + 4. * t,
                -14. + 26. * t,
                12. - 2. * t,
                26. / n as f32 + 0.4,
            ],
            -34.,
            27. + 7. * (PI * t).sin() + 2. * odd(i + 3),
        );
    }
    let m = s.steps(12, 9, 6);
    for i in 0..m {
        let [a, b] = [i, i + 1].map(|k| k as f32 / m as f32);
        let x = |u: f32| -16. + 44. * u;
        let mid = 0.5 * (a + b);
        // The hole starts here and stops there.
        let u = (mid - 0.3) / 0.5;
        let top = 34. - 17. * mid.powi(2) - 1.4 * odd(i);
        let col = tone(c, (18. * odd(i + 20)) as i32 - 9);
        let plan = [0.5 * (x(a) + x(b)), 13., x(b) - x(a) + 0.04, 9.5 - 2. * mid];
        if (0. ..1.).contains(&u) {
            let roof = 17. * (1. - (2. * u - 1.).powi(2)).max(0.).sqrt() + 2.;
            s.block(col, plan, roof.min(top - 5.), top);
        } else {
            s.block(col, plan, -34., top);
        }
    }
    for i in 0..3 {
        s.boulder(
            tone(c, -20),
            Vec2::new(34. + 7. * i as f32, 13. + 2. * odd(i)),
            0.,
            2.4 - 0.5 * i as f32,
        );
    }
    if phase == "mary" {
        // There's a lady like this down the coast. She's got a hammer and a dog, and she found a sea monster, and a man put his name on it.
        folk(s, &[(6., -20.)], y);
        s.beam(
            OAK,
            Vec3::new(6.5, y + 0.9, -20.),
            Vec3::new(7., y + 1.4, -20.),
            0.04,
        );
        let d = Vec2::new(4., -19.);
        s.block(WHITE, [d.x, d.y, 0.8, 0.26], y + 0.3, y + 0.62);
        s.block(
            [42, 40, 42],
            [d.x + 0.45, d.y, 0.3, 0.24],
            y + 0.56,
            y + 0.86,
        );
        for (a, b) in [(-0.3, -0.08), (-0.3, 0.08), (0.3, -0.08), (0.3, 0.08)] {
            s.rod(
                WHITE,
                point(d + Vec2::new(a, b), y),
                point(d + Vec2::new(a, b), y + 0.35),
                0.04,
            );
        }
        s.block(FLINT, [9., -20., 2.4, 1.6], 0., y + 0.3);
        for i in 0..7 {
            let a = 0.6 * i as f32;
            let p = Vec2::new(9., -20.) + (0.1 + 0.07 * i as f32) * Vec2::from_angle(a * 1.6);
            s.boulder([212, 196, 156], p, y + 0.32, 0.07 + 0.02 * i as f32);
        }
    } else {
        for i in 0..s.steps(16, 11, 5) {
            let p = Vec2::new(-10. + 50. * odd(i), -25. + 8. * odd(i + 13));
            folk(s, &[(p.x, p.y)], y);
            s.block(
                [[222, 82, 72], [82, 142, 196], [242, 206, 92]][i % 3],
                [p.x + 1.2, p.y, 0.8, 1.8],
                y - 0.02,
                y + 0.05,
            );
        }
        for k in 0..s.steps(16, 11, 5) {
            s.block(
                [166, 132, 96],
                [44., -30. + 0.6 * k as f32, 2., 0.7],
                0.,
                11. - 0.62 * k as f32,
            );
        }
    }
}

/// Højerup Old Church. Every Christmas it takes one step back from the edge. It missed one.
pub(super) fn hojerup(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let top = 36.;
    let y = top + 0.4;
    // Where the edge is. It starts off fifty metres away, and it comes and gets you.
    let edge = match phase {
        "new" => 46.,
        "coffins" => 22.,
        _ => 6.6,
    };
    let n = s.steps(16, 11, 6);
    for i in 0..n {
        let x = -52. + 104. * (i as f32 + 0.5) / n as f32;
        let e = edge - 3. * odd(i + 4) * f32::from(x.abs() > 9.);
        let w = 104. / n as f32 + 0.02;
        let deep = e + 34.;
        // Chalk at the bottom. Then a stripe, and that's all the dinosaurs dead. Then more chalk, but a different sort, with nobody in it.
        s.block(
            tone(CHALK, -(9. * odd(i)) as i32),
            [x, e - 2. - 0.5 * deep, w, deep],
            -34.,
            11.,
        );
        s.block([72, 70, 66], [x, e - 1.7 - 0.5 * deep, w, deep], 11., 11.5);
        for k in 0..4 {
            s.block(
                tone([226, 216, 190], if k % 2 == 0 { 0 } else { -12 }),
                [x, e - 0.5 * deep - 0.3 * (k % 2) as f32, w, deep],
                11.5 + 6. * k as f32,
                17.5 + 6. * k as f32,
            );
        }
        s.block(
            [122, 152, 86],
            [x, e - 0.5 * deep - 0.5, w, deep - 0.6],
            35.5,
            top + 0.02,
        );
    }
    s.block([206, 204, 192], [0., edge + 6., 104., 12.], -34., 1.);
    let c: Colour = [230, 222, 200];
    // The church. It's chalk as well: it's made of the cliff, so it knew. The altar end's at +z.
    let choir = phase == "new" || phase == "coffins";
    s.block(c, [0., -8., 8., 15.], top - 0.5, y + 6.4);
    s.block(FLINT, [0., -8., 8.06, 15.06], y + 2., y + 2.3);
    s.block(FLINT, [0., -8., 8.06, 15.06], y + 4., y + 4.3);
    s.placed(Vec2::new(0., -8.), 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 15.4, 8.6], y + 6.4, 4.2)
    });
    s.block(c, [0., -17., 6.6, 5.6], top - 0.5, y + 11.);
    s.placed(Vec2::new(0., -17.), 0., |s| {
        s.ridged(TILE, [0., 0., 6.8, 6.], y + 11., 3.4)
    });
    for e in [-1., 1.] {
        for z in [-12., -6.] {
            s.light(
                DARK,
                Vec3::new(4.04 * e, y + 2.6, z),
                Vec2::new(e, 0.),
                [1., 2.2],
                true,
            );
        }
    }
    if choir {
        s.block(c, [0., 2.4, 6.4, 6.4], top - 0.5, y + 5.4);
        s.placed(Vec2::new(0., 2.4), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 6.8, 7.], y + 5.4, 3.4)
        });
        s.light(
            DARK,
            Vec3::new(0., y + 1.8, 5.64),
            Vec2::Y,
            [1.2, 2.4],
            true,
        );
    } else {
        s.light(DARK, Vec3::new(0., y, -0.46), Vec2::Y, [3.4, 5.], true);
    }
    match phase {
        "coffins" => {
            for i in 0..6 {
                // They're coming out. They'd been told they could stay there.
                let p = Vec2::new(-13. + 5. * i as f32, edge + 3. + 3. * odd(i));
                s.block([122, 92, 66], [p.x, p.y, 0.8, 2.], 0.9, 1.5);
                s.block(
                    [122, 92, 66],
                    [-14. + 5.4 * i as f32, edge - 0.2, 0.7, 2.],
                    y - 2. - 0.4 * odd(i),
                    y - 1.5 - 0.4 * odd(i),
                );
            }
            folk(s, &[(6., 14.), (7., 12.)], y);
            folk(s, &[(2., edge + 8.), (3., edge + 7.)], 1.);
        }
        "fell" => {
            for i in 0..s.steps(26, 17, 8) {
                s.block(
                    [c, CHALK, TILE][i % 3],
                    [-8. + 16. * odd(i), edge + 1. + 9. * odd(i + 31), 1.6, 1.3],
                    0.8,
                    1.4 + 2.2 * odd(i + 62),
                );
            }
            for i in 0..s.steps(22, 14, 6) {
                folk(s, &[(-26. + 52. * odd(i + 5), -26. + 14. * odd(i + 90))], y);
            }
        }
        "new" => folk(s, &[(8., -20.), (9., -21.), (-9., 6.), (12., 24.)], y),
        _ => {
            s.block([172, 146, 112], [0., 3., 6.4, 6.6], y - 0.4, y - 0.1);
            for (a, b, l, w) in [
                (3.2, 3., 0.08, 6.6),
                (-3.2, 3., 0.08, 6.6),
                (0., 6.3, 6.4, 0.08),
            ] {
                s.block([112, 116, 118], [a, b, l, w], y + 0.9, y + 1.);
                s.block([112, 116, 118], [a, b, l, w], y + 0.4, y + 0.46);
            }
            folk(s, &[(1., 4.), (-1., 5.)], y - 0.1);
            folk(s, &[(7., -21.), (8., -20.), (-8., -14.)], y);
        }
    }
    for i in 0..6 {
        aloft(
            s,
            Vec2::new(-44. + 17. * i as f32, -26.),
            y,
            7. + 3. * odd(i),
            i,
        );
    }
}

/// Møns Klint. It's as high as a cathedral, and it's made of tiny shells, and somebody's planted a wood on top. They keep getting trees in the sea.
pub(super) fn mon(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 1.;
    s.block([186, 186, 176], [0., 24., 190., 26.], -34., y);
    // Bits of it stick up. They've got names. That one was the Summer Spire.
    let n = s.steps(16, 11, 7);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = -94. + 188. * t;
        let high = 128. * (0.62 + 0.38 * (1. - (2.6 * (t - 0.42)).powi(2)).max(0.));
        let w = 188. / n as f32 + 0.04;
        let out = 6. * odd(i + 13);
        for k in 0..4 {
            let [lo, hi] = [k, k + 1].map(|j| high * j as f32 / 4.);
            let back = 5.4 * k as f32;
            s.block(
                tone(CHALK, -(8. * odd(i + k)) as i32),
                [x, -24. - 0.5 * back + 0.5 * out, w, 72. - back + out],
                if k == 0 { -34. } else { lo },
                hi,
            );
            if s.near() {
                // Flint. It goes in dotted lines, as if you were supposed to cut there.
                s.block(
                    FLINT,
                    [x, -24. - 0.5 * back + 0.5 * out, w, 72.1 - back + out],
                    hi - 9.,
                    hi - 8.6,
                );
            }
        }
        let edge = -24. + 36. - 16.2 + out;
        s.block(
            TURF,
            [x, 0.5 * (edge - 60.), w, 60. + edge],
            high,
            high + 0.5,
        );
        for j in 0..s.steps(3, 2, 1) {
            aloft(
                s,
                Vec2::new(x + 6. * odd(i + j) - 3., edge - 5. - 12. * j as f32),
                high,
                11. + 4. * odd(i + 3 * j),
                i + j,
            );
        }
    }
    s.boulder([82, 118, 62], Vec2::new(-15., -12.), 138.6, 6.);
    if phase == "spire" {
        s.post(
            CHALK,
            Vec2::new(48., 21.),
            &[(11., -8.), (8., 34.), (4., 72.), (0.6, 102.)],
            s.steps(8, 6, 5),
        );
    } else {
        // It went all at once, in the night, three hundred metres out. The sea was white for a year.
        for i in 0..s.steps(24, 16, 8) {
            let p = Vec2::new(30. + 40. * odd(i), 22. + 34. * odd(i + 24));
            s.boulder(
                tone(CHALK, -(10. * odd(i)) as i32),
                p,
                0.6,
                2. + 3. * odd(i + 48),
            );
        }
        for i in 0..5 {
            let p = Vec2::new(36. + 7. * i as f32, 34. + 12. * odd(i + 5));
            s.beam(
                [122, 106, 92],
                point(p, 2.),
                point(p + Vec2::new(8. * odd(i) - 4., 7.), 3.4),
                0.36,
            );
        }
    }
    // Four hundred and something steps. It's all right going down.
    let k = s.steps(40, 24, 9);
    for i in 0..k {
        let t = i as f32 / k as f32;
        let zig = if (i / 5) % 2 == 0 {
            (i % 5) as f32
        } else {
            5. - (i % 5) as f32
        };
        s.block(
            [156, 126, 92],
            [-52. + 2.4 * zig, 19.6 - 6. * t, 2.6, 2.6],
            y + 74. * t - 0.4,
            y + 74. * t,
        );
        if s.near() {
            s.rod(
                OAK,
                Vec3::new(-52. + 2.4 * zig, y + 74. * t, 20.8 - 6. * t),
                Vec3::new(-52. + 2.4 * zig, y + 74. * t + 1., 20.8 - 6. * t),
                0.06,
            );
        }
    }
    folk(
        s,
        &[(-50., 27.), (-46., 29.), (-20., 28.), (4., 30.), (5., 29.)],
        y,
    );
    if phase == "belemnite" {
        folk(s, &[(8., 28.), (12., 31.)], y);
    }
}

/// Knudeklint, on Fur. Every stripe's a volcano going off, in Scotland. There's a hundred and seventy-nine, and somebody's numbered them.
pub(super) fn knude(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 1.;
    s.block([206, 192, 162], [0., 20., 104., 16.], -34., y);
    let pale: Colour = [222, 202, 162];
    let ash: Colour = [66, 62, 62];
    let n = s.steps(26, 18, 9);
    let rows = s.steps(16, 11, 6);
    for i in 0..n {
        let x = -52. + 104. * (i as f32 + 0.5) / n as f32;
        let w = 104. / n as f32 + 0.03;
        // The ice came and pushed, and it went like a rug.
        let bend = 5. * (0.075 * x).sin() + 0.1 * x;
        let hi = 24. - 0.004 * x * x + 1.2 * odd(i);
        s.block(pale, [x, -6., w, 36.], -34., hi);
        for k in 0..rows {
            let h = bend + 1.8 * k as f32 * 16. / rows as f32 + 0.8 * odd(k);
            if h > 1.2 && h < hi - 1.4 {
                s.block(
                    tone(ash, (24. * odd(k + 3)) as i32),
                    [x, -5.96, w, 36.04],
                    h,
                    h + 0.24 + 0.3 * odd(k + 11),
                );
            }
        }
        s.block(TURF, [x, -6.6, w, 35.], hi, hi + 0.4);
    }
    if phase == "digging" {
        // They dig it out for bricks. They're bricks that float. And it's in the cat's tray.
        for k in 0..4 {
            s.block(
                [206, 176, 132],
                [30., 15.6, 9. - 1.4 * k as f32, 3.],
                0.9 + 0.8 * k as f32,
                1.7 + 0.8 * k as f32,
            );
        }
        folk(s, &[(22., 16.), (24., 18.), (36., 17.), (-6., 18.)], y);
        s.block(OAK, [18., 17., 2.2, 1.2], y + 0.5, y + 1.2);
        s.beam(
            OAK,
            Vec3::new(18., y + 0.45, 16.5),
            Vec3::new(18., y + 0.45, 17.5),
            0.4,
        );
    } else {
        // A turtle. It's fifty-five million years old, and it's still got its skin on. It's this long.
        s.block(pale, [-4., 18., 3.4, 2.4], 0., y + 0.6);
        s.boulder([72, 52, 42], Vec2::new(-4., 18.), y + 0.42, 0.5);
        for (a, b) in [(0.7, 0.5), (0.7, -0.5), (-0.6, 0.4), (-0.6, -0.4)] {
            s.beam(
                [72, 52, 42],
                Vec3::new(-4., y + 0.64, 18.),
                Vec3::new(-4. + a, y + 0.64, 18. + b),
                0.09,
            );
        }
        folk(
            s,
            &[
                (-6.4, 18.4),
                (-5., 20.),
                (10., 19.),
                (12., 20.),
                (-24., 18.),
            ],
            y,
        );
        for k in 0..s.steps(22, 14, 6) {
            let t = k as f32 / s.steps(22, 14, 6) as f32;
            s.block(
                [156, 126, 92],
                [-34., 13. - 3. * t, 2., 1.2 + 6. * t],
                y + 22. * t - 0.4,
                y + 22. * t,
            );
        }
    }
    for i in 0..5 {
        sheep(
            s,
            Vec2::new(-34. + 15. * i as f32, -12. - 5. * odd(i)),
            24.4 - 0.004 * (-34. + 15. * i as f32).powi(2) + 0.6,
        );
    }
}
