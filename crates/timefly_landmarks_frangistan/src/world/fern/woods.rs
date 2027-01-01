//! The ones with trees in.
use super::*;

/// Rothwald. This is what it does if you leave it alone. It's mostly falling over, slowly.
pub(super) fn rothwald(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([112, 112, 72], [0., 0., 92., 70.], 0., y);
    for i in 0..s.steps(34, 24, 14) {
        let p = Vec2::new(-43. + 86. * odd(i), -32. + 64. * odd(i + 41));
        if p.length() < 9. {
            continue;
        }
        if i % 4 == 1 {
            // Some of them are pointy ones. They don't argue.
            let h = 24. + 10. * odd(i + 5);
            s.post([92, 74, 58], p, &[(0.5, 0.3), (0.4, 0.3 * h)], 6);
            s.post(
                [58, 88, 62],
                p,
                &[(0.12 * h, 0.22 * h), (0.07 * h, 0.6 * h), (0., h)],
                7,
            );
        } else {
            beech(s, p, 24. + 10. * odd(i + 9), i);
        }
    }
    s.post(
        [92, 74, 58],
        Vec2::new(-34., -24.),
        &[(0.5, 0.3), (0.4, 10.)],
        6,
    );
    s.post(
        [58, 88, 62],
        Vec2::new(-34., -24.),
        &[(4., 7.5), (2.4, 21.), (0., 35.)],
        7,
    );
    for i in 0..6 {
        log(
            s,
            Vec2::new(-30. + 12. * i as f32, -14. + 28. * odd(i + 60)),
            9. + 9. * odd(i),
            0.6,
            3. * odd(i + 8),
            y,
        );
    }
    // A dead one standing up, with shelves on. The shelves are mushrooms.
    s.post(
        [176, 168, 152],
        Vec2::new(-3., -2.),
        &[(1., 0.3), (0.7, 6.), (0.2, 9.)],
        8,
    );
    for i in 0..5 {
        let v = Vec2::from_angle(1.9 * i as f32);
        s.post(
            [222, 206, 176],
            Vec2::new(-3., -2.) + 0.7 * v,
            &[(0.1, 1.6 + i as f32), (0.5, 1.8 + i as f32)],
            7,
        );
    }
    match phase {
        "monks" => {
            // Two lots of monks, and a stone in the middle. The stone's winning.
            s.block([172, 170, 162], [2., 2., 0.6, 0.6], y, y + 1.4);
            for (x, z) in [
                (-1., 3.),
                (-1.6, 4.4),
                (-0.8, 5.4),
                (5., 2.6),
                (5.6, 4.),
                (4.8, 5.2),
            ] {
                let c: Colour = if x < 2. {
                    [236, 232, 222]
                } else {
                    [44, 42, 44]
                };
                s.post(c, Vec2::new(x, z), &[(0.4, y), (0.22, y + 1.3)], 8);
                s.boulder([226, 182, 146], Vec2::new(x, z), y + 1.5, 0.18);
            }
        }
        "axes" => {
            for i in 0..5 {
                s.post(
                    [206, 172, 122],
                    Vec2::new(4. + 2. * odd(i), -5. + 2.6 * i as f32),
                    &[(0.6, y), (0.55, y + 0.7)],
                    8,
                );
            }
            folk(s, &[(1., 4.), (2., 5.), (4., 6.)], y);
        }
        _ => folk(s, &[(2., 4.), (3., 4.8)], y),
    }
}

/// Białowieża. It's the last bit of the wood that used to be all of it.
pub(super) fn bialowieza(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([122, 146, 82], [0., 0., 96., 74.], 0., y);
    for i in 0..s.steps(30, 21, 12) {
        let a = TAU * i as f32 / s.steps(30, 21, 12) as f32;
        let p = Vec2::new(
            (38. + 6. * odd(i)) * a.cos(),
            (28. + 6. * odd(i + 7)) * a.sin(),
        );
        if a.sin() > 0.8 {
            continue;
        }
        beech(s, p, 22. + 9. * odd(i + 2), i + 5);
    }
    // The oak. It's forty-one metres, if you count the top.
    let o = Vec2::new(-14., -10.);
    s.post(
        [112, 96, 78],
        o,
        &[(1.7, 0.3), (1.05, 2.4), (0.9, 24.), (0.2, 36.)],
        s.steps(11, 8, 6),
    );
    for i in 0..s.steps(9, 7, 5) {
        s.boulder(
            tone([92, 122, 58], (24. * odd(i)) as i32 - 12),
            o + (2. + 4. * odd(i + 3)) * Vec2::from_angle(2.4 * i as f32),
            23. + 1.2 * i as f32,
            4.2,
        );
    }
    s.boulder([98, 130, 62], o, 37., 4.);
    log(s, Vec2::new(-26., 12.), 14., 0.7, 0.5, y);
    log(s, Vec2::new(24., -14.), 11., 0.6, 2.2, y);
    let herd = match phase {
        "tsar" => 7,
        "none" => 0,
        "back" => 4,
        _ => s.steps(16, 11, 6),
    };
    for i in 0..herd {
        bison(
            s,
            Vec2::new(-4. + 24. * odd(i + 2), -4. + 20. * odd(i + 15)),
            y,
            i,
        );
    }
    match phase {
        "tsar" => folk(s, &[(-12., 14.), (-13., 15.4), (-10., 15.), (-14., 13.)], y),
        "none" => folk(s, &[(2., 8.)], y),
        "back" => {
            // They've got a fence, for the four of them. It's not that they don't trust them. It's everybody else.
            for i in 0..14 {
                let x = -8. + 2.6 * i as f32;
                s.rod(OAK, Vec3::new(x, y, 18.), Vec3::new(x, y + 2.2, 18.), 0.12);
            }
            for h in [0.7, 1.4, 2.] {
                s.beam(
                    [162, 132, 96],
                    Vec3::new(-8., y + h, 18.),
                    Vec3::new(25.8, y + h, 18.),
                    0.09,
                );
            }
            folk(s, &[(4., 20.), (5.2, 20.4)], y);
        }
        _ => {
            // A bale of hay on a roof with no house. It's a café.
            s.block([206, 182, 112], [18., 12., 4., 2.], y + 0.6, y + 2.);
            for (x, z) in [(15.6, 10.6), (15.6, 13.4), (20.4, 10.6), (20.4, 13.4)] {
                s.rod(OAK, Vec3::new(x, y, z), Vec3::new(x, y + 3., z), 0.12);
            }
            s.ridged([128, 104, 78], [18., 12., 6., 4.4], y + 3., 1.6);
            folk(s, &[(-14., 26.), (-12.8, 26.4)], y);
        }
    }
}

/// Baikushev's pine. It was here before the country was. Well, just about the same.
pub(super) fn pine(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([122, 136, 86], [0., 0., 62., 50.], 0., y);
    let old = phase != "young";
    let (h, r) = if old { (24., 1.24) } else { (13., 0.5) };
    s.post(
        [128, 112, 98],
        Vec2::ZERO,
        &[
            (1.35 * r, 0.3),
            (r, y + 1.3),
            (0.8 * r, 0.6 * h),
            (0.15 * r, 0.95 * h),
        ],
        s.steps(14, 10, 7),
    );
    // It's lost some off this side. You would.
    for i in 0..s.steps(14, 10, 6) {
        let t = i as f32 / s.steps(14, 10, 6) as f32;
        let v = Vec2::from_angle(2.4 * i as f32);
        let at = h * (0.36 + 0.52 * t);
        let out = 0.22 * h * (1. - 0.7 * t);
        s.beam(
            [118, 102, 88],
            point(0.3 * r * v, at),
            point(out * v, at + 0.05 * h),
            0.12 * r + 0.05,
        );
        s.boulder(
            tone([62, 92, 62], (22. * odd(i)) as i32 - 11),
            out * v,
            at + 0.07 * h,
            0.085 * h,
        );
    }
    s.boulder([66, 98, 64], Vec2::ZERO, 0.93 * h, 0.09 * h);
    for i in 0..s.steps(12, 9, 5) {
        let p = Vec2::new(-28. + 56. * odd(i), -21. + 9. * odd(i + 12));
        let k = 11. + 7. * odd(i + 4);
        s.post([106, 86, 70], p, &[(0.35, 0.3), (0.25, 0.3 * k)], 6);
        s.post([56, 88, 62], p, &[(0.16 * k, 0.24 * k), (0., k)], 7);
    }
    for i in 0..8 {
        s.boulder(
            [168, 166, 162],
            Vec2::new(-24. + 48. * odd(i + 70), 6. + 14. * odd(i + 80)),
            y,
            0.5 + 0.9 * odd(i),
        );
    }
    if old {
        // They've put a fence round, so it can't get out.
        let n = s.steps(16, 12, 8);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| 4.6 * Vec2::from_angle(TAU * k as f32 / n as f32));
            s.rod(OAK, point(a, y), point(a, y + 1.1), 0.07);
            s.beam(OAK, point(a, y + 0.95), point(b, y + 0.95), 0.05);
        }
        folk(s, &[(1., 6.), (2.2, 6.4), (3.4, 5.8), (-2., 7.)], y);
    } else {
        folk(s, &[(4., 5.)], y);
    }
}

/// A levada. It's a ditch. It goes along the side of a cliff, and it only goes down a tiny bit, so it takes all day.
pub(super) fn levada(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [102, 96, 88];
    s.block([86, 118, 66], [0., 10., 90., 56.], 0., 0.7);
    // The cliff's at the back. The ledge is halfway up, and it's this wide. That's not very.
    for i in 0..9 {
        let x = -40. + 10. * i as f32;
        let top = 36. - 3. * odd(i + 3);
        s.block(
            tone(rock, (20. * odd(i)) as i32 - 10),
            [x, -10., 10.02, 14.],
            0.4,
            15.,
        );
        s.block(
            tone(rock, (20. * odd(i + 9)) as i32 - 10),
            [x, -11.6 - odd(i), 10.02, 10.4],
            15.,
            top,
        );
        s.boulder([72, 112, 58], Vec2::new(x, -12.), top - 0.5, 4.2);
    }
    let made = if phase == "ropes" { 6. } else { 45. };
    let mid = 0.5 * (made - 45.);
    s.block([152, 148, 140], [mid, -4.9, made + 45., 0.3], 15., 15.7);
    s.block([152, 148, 140], [mid, -5.9, made + 45., 0.3], 15., 15.7);
    s.block(POND, [mid, -5.4, made + 45., 0.7], 15., 15.5);
    // The water comes out there. It fell off the top, and they caught it.
    s.block([226, 238, 244], [-30., -6.1, 1.4, 0.3], 15.5, 34.);
    for i in 0..s.steps(16, 11, 6) {
        let p = Vec2::new(-42. + 84. * odd(i), 6. + 28. * odd(i + 16));
        s.post([112, 98, 82], p, &[(0.5, 0.4), (0.3, 6.)], 6);
        s.boulder(
            tone([66, 102, 56], (24. * odd(i)) as i32 - 12),
            p,
            7.5 + 2. * odd(i + 2),
            3.6,
        );
    }
    if phase == "ropes" {
        // That's them. They did it hanging up. If you dropped your hammer you'd to go home.
        for i in 0..4 {
            let x = 7. + 5. * i as f32;
            s.rod(
                [206, 186, 142],
                Vec3::new(x, 33., -5.9),
                Vec3::new(x, 15.4, -5.2),
                0.05,
            );
            s.beam(
                OAK,
                Vec3::new(x - 0.7, 15.2, -4.9),
                Vec3::new(x + 0.7, 15.2, -4.9),
                0.08,
            );
            folk(s, &[(x, -4.8)], 15.3);
        }
        folk(s, &[(2., -4.), (-1., -4.)], 15.);
    } else {
        for i in 0..s.steps(24, 14, 6) {
            let x = -43. + 86. * i as f32 / s.steps(24, 14, 6) as f32;
            s.rod(
                [122, 126, 122],
                Vec3::new(x, 15., -3.3),
                Vec3::new(x, 16.1, -3.3),
                0.04,
            );
        }
        s.beam(
            [122, 126, 122],
            Vec3::new(-43., 16.1, -3.3),
            Vec3::new(43., 16.1, -3.3),
            0.03,
        );
        folk(s, &[(-6., -4.), (-4.8, -4.), (-3.6, -4.), (12., -4.)], 15.);
    }
}

/// Garajonay. There's a hill, and a hole, and another hill, and he's on this one and his dinner's on that one.
pub(super) fn whistle(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block([76, 108, 58], [0., 0., 96., 60.], 0., 0.7);
    for (e, h) in [(-1., 17.), (1., 15.)] {
        for k in 0..5 {
            let k = k as f32;
            let size = |k: f32| [31. - 2.6 * k, 42. - 3.4 * k];
            let [l, w] = size(k);
            let c = tone([112, 104, 82], (k as i32 % 2) * 12 - 6);
            s.taper(
                c,
                [e * 32., 0., l, w],
                0.4 + 0.2 * h * k,
                0.4 + 0.2 * h * (k + 1.),
                size(k + 1.),
            );
        }
        for i in 0..s.steps(9, 6, 3) {
            let p = Vec2::new(e * (31. + 7. * odd(i)), -11. + 22. * odd(i + 9));
            if p.y.abs() > 3. {
                s.post([106, 96, 82], p, &[(0.34, h), (0.2, h + 4.4)], 5);
                s.boulder(
                    tone([62, 98, 54], (26. * odd(i)) as i32 - 13),
                    p,
                    h + 4.6 + odd(i),
                    2.,
                );
            }
        }
        // Two fingers in, and off it goes. It's five kilometres, if nobody's talking.
        folk(s, &[(e * 30.6, 0.)], h + 0.4);
    }
    for i in 0..s.steps(26, 18, 9) {
        let p = Vec2::new(-12. + 24. * odd(i), -27. + 54. * odd(i + 26));
        s.post([98, 88, 74], p, &[(0.4, 0.4), (0.24, 5.)], 5);
        s.boulder(
            tone([66, 104, 58], (26. * odd(i)) as i32 - 13),
            p,
            6. + 2. * odd(i + 4),
            2.8,
        );
    }
    if phase == "guanche" {
        for i in 0..5 {
            let p = Vec2::new(27. + 1.4 * odd(i), -6. + 1.7 * i as f32);
            s.beam(
                [152, 118, 86],
                point(p, 16.),
                point(p + Vec2::new(0.8, 0.), 16.),
                0.24,
            );
            s.boulder([152, 118, 86], p + Vec2::new(1.1, 0.), 16.2, 0.17);
        }
    } else {
        // It's a lesson. You have to do it at school, and you get told off for not whistling.
        folk(
            s,
            &[
                (-29., 3.),
                (-29.6, 4.),
                (-29., 5.),
                (-30.2, 5.4),
                (-30.4, 3.4),
            ],
            17.4,
        );
        for x in [-29.4, 29.4] {
            for z in [-5., 0., 5.] {
                s.rod(OAK, Vec3::new(x, 15., z), Vec3::new(x, 18.4, z), 0.06);
            }
            s.beam(OAK, Vec3::new(x, 18.3, -5.), Vec3::new(x, 18.3, 5.), 0.06);
        }
    }
}

/// Fisht. The top's white all year. The bison don't go up there, there's nothing on.
pub(super) fn fisht(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([124, 154, 84], [0., 6., 116., 84.], 0., y);
    for (i, (x, z, r, h)) in [
        (-8., -20., 26., 62.),
        (22., -24., 21., 46.),
        (-36., -22., 18., 38.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let n = s.steps(9, 7, 5);
        let line = [(1., 0.), (0.76, 0.3), (0.5, 0.62), (0.2, 0.92), (0.03, 1.)];
        for k in 0..4 {
            let [a, b] = [line[k], line[k + 1]];
            let c: Colour = if k > 1 {
                [240, 243, 248]
            } else {
                [156, 154, 146]
            };
            s.placed(p, 0.5 * odd(i + k), |s| {
                s.post(
                    tone(c, 6 * (k % 2) as i32 - 3),
                    Vec2::ZERO,
                    &[(r * a.0, h * a.1), (r * b.0, h * b.1)],
                    n,
                )
            });
        }
    }
    for i in 0..s.steps(18, 12, 6) {
        let p = Vec2::new(-54. + 108. * odd(i), 34. + 11. * odd(i + 18));
        s.post([56, 86, 62], p, &[(2.2, 1.6), (0., 13. + 5. * odd(i))], 7);
        s.rod(OAK, point(p, y), point(p, 2.), 0.3);
    }
    let herd = match phase {
        "calf" => 5,
        "last" => 3,
        _ => s.steps(14, 10, 5),
    };
    for i in 0..herd {
        bison(
            s,
            Vec2::new(-20. + 40. * odd(i), 10. + 16. * odd(i + 14)),
            y,
            i + 3,
        );
    }
    match phase {
        // He's little, and he's going to Germany. He doesn't know. Nobody's told him he's important.
        "calf" => {
            s.block(OAK, [16., 26., 2.4, 1.5], y + 0.4, y + 0.6);
            for x in [15., 15.7, 16.4, 17.] {
                for z in [25.4, 26.6] {
                    s.rod(
                        OAK,
                        Vec3::new(x, y + 0.6, z),
                        Vec3::new(x, y + 1.9, z),
                        0.06,
                    );
                }
            }
            s.beam(
                [152, 104, 70],
                Vec3::new(15.6, y + 1.1, 26.),
                Vec3::new(16.4, y + 1.1, 26.),
                0.26,
            );
            folk(s, &[(13.6, 26.), (18.4, 26.4)], y);
        }
        "last" => folk(s, &[(30., 30.), (31.4, 30.6), (32., 29.)], y),
        _ => folk(s, &[(-32., 28.), (-31., 28.6)], y),
    }
    for i in 0..5 {
        tree(
            s,
            Vec2::new(-50. + 5. * i as f32, 18. + 8. * odd(i)),
            6. + 3. * odd(i),
            i,
        );
    }
}
