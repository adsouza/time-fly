//! The outsides.
use super::*;

/// The Sphinx, on the Jungfraujoch. They dug for sixteen years, up the inside of a mountain, so that people could get out and be cold.
pub(super) fn joch(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block(SNOW, [0., 0., 110., 80.], 0., y);
    // The rock's a ridge, and the house is on the very end of it, like somebody on a diving board.
    crag(s, [112, 104, 98], Vec2::new(6., -4.), [26., 44.], 0., 2);
    crag(s, [122, 114, 106], Vec2::new(-12., 2.), [22., 34.], 0., 5);
    crag(s, [106, 98, 94], Vec2::new(24., -10.), [20., 30.], 0., 8);
    for i in 0..s.steps(10, 8, 4) {
        s.boulder(
            SNOW,
            Vec2::new(-30. + 6. * i as f32, 15. + 5. * odd(i)),
            1.5,
            5. + 3. * odd(i + 9),
        );
    }
    s.block(DARK, [-22., 20.6, 5., 1.], 0., 5.);
    s.block([142, 132, 122], [-22., 20., 7., 1.6], 5., 6.);
    if phase == "digging" {
        for e in [-0.4, 0.4] {
            s.beam(
                [92, 88, 86],
                Vec3::new(-22. + e, 0.9, 20.),
                Vec3::new(-22. + e, 0.9, 36.),
                0.05,
            );
        }
        for k in 0..3 {
            s.block(
                [112, 82, 60],
                [-22., 24. + 3. * k as f32, 1.4, 2.],
                y + 0.4,
                y + 1.3,
            );
            s.boulder(ROCK, Vec2::new(-22., 24. + 3. * k as f32), y + 1.4, 0.7);
        }
        // Thirty tons of dynamite. It went bang when nobody'd asked it to.
        for i in 0..6 {
            s.block(
                [172, 62, 46],
                [
                    -10. + 1.2 * (i % 3) as f32,
                    27. + 0.9 * (i / 3) as f32,
                    1.1,
                    0.8,
                ],
                y,
                y + 0.7,
            );
        }
        folk(
            s,
            &[
                (-19., 24.),
                (-25., 27.),
                (-20., 31.),
                (-7., 29.),
                (-26., 34.),
            ],
            y,
        );
        return;
    }
    let (p, top) = (Vec2::new(6., -4.), 41.);
    s.block([172, 176, 180], [p.x, p.y, 15., 8.], top - 6., top + 3.);
    s.block(
        [152, 156, 162],
        [p.x - 1., p.y, 10., 7.],
        top + 3.,
        top + 7.,
    );
    s.block([92, 96, 102], [p.x, p.y, 17., 10.4], top - 0.3, top);
    for t in along(13., 6) {
        for e in [-1., 1.] {
            s.square_pane(
                [132, 172, 202],
                Vec3::new(p.x + t, top + 0.8, p.y + 4.04 * e),
                Vec2::new(0., e),
                [1.6, 1.5],
            );
        }
    }
    s.post(
        [206, 210, 214],
        p + Vec2::new(-2., 0.),
        &[(3., top + 7.), (3., top + 8.4)],
        s.steps(16, 12, 8),
    );
    s.boulder([206, 210, 214], p + Vec2::new(-2., 0.), top + 8.4, 2.95);
    s.post(
        [206, 210, 214],
        p + Vec2::new(4.6, 0.),
        &[(1., top + 3.), (1., top + 5.4), (0., top + 6.4)],
        10,
    );
    for k in 0..s.steps(16, 12, 6) {
        let a = TAU * k as f32 / s.steps(16, 12, 6) as f32;
        let q = p + Vec2::from_angle(a) * Vec2::new(8.4, 5.1);
        s.rod([92, 96, 102], point(q, top), point(q, top + 1.1), 0.05);
    }
    folk(
        s,
        &[
            (p.x + 7.9, p.y + 2.),
            (p.x - 7.9, p.y - 3.),
            (p.x + 2., p.y + 4.7),
        ],
        top,
    );
    folk(s, &[(-19., 24.), (-20., 28.), (-16., 30.), (-10., 31.)], y);
    s.rod(
        [172, 176, 180],
        Vec3::new(-14., y, 32.),
        Vec3::new(-14., y + 6., 32.),
        0.08,
    );
    s.block([212, 42, 42], [-12.9, 32., 2.2, 0.06], y + 3.8, y + 6.);
    s.block(WHITE, [-12.9, 32., 1.3, 0.1], y + 4.7, y + 5.1);
    s.block(WHITE, [-12.9, 32., 0.4, 0.1], y + 4.25, y + 5.55);
}

/// The Three Peaks of Lavaredo. The big one's three thousand metres, less one. You'd think somebody'd have put a stone on it.
pub(super) fn cime(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    let c: Colour = [214, 186, 152];
    s.block([186, 178, 158], [0., 0., 190., 110.], 0., y);
    // The straight side's at +z. It leans out. If you dropped a sandwich off the top it wouldn't touch.
    for (k, (x, r, h)) in [(-52., 24., 104.), (2., 28., 120.), (46., 16., 82.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, -14.);
        let bands = s.steps(12, 9, 5);
        for i in 0..bands {
            let [a, b] = [i, i + 1].map(|j| j as f32 / bands as f32);
            let w = r * (1. - 0.62 * a.powf(1.5));
            let front = 12. + 2. * a;
            let ring = [
                Vec2::new(-w, front - 4.),
                Vec2::new(-0.6 * w, front),
                Vec2::new(0.55 * w, front + 0.6),
                Vec2::new(w, front - 5.),
                Vec2::new(0.8 * w, -12. + 7. * a),
                Vec2::new(-0.7 * w, -13. + 8. * a),
            ];
            s.polygon(
                tone(c, [0, -12, 6, -5][(i + k) % 4]),
                &ring.map(|q| p + q),
                h * a,
                h * b + 0.02,
            );
        }
        s.boulder(tone(c, -8), p + Vec2::new(0., 4.), h, 0.2 * r);
        for i in 0..s.steps(9, 7, 3) {
            s.boulder(
                tone(c, -14),
                p + Vec2::new(r * (2. * odd(i) - 1.), 15. + 9. * odd(i + 9)),
                0.6,
                1.8 + 2. * odd(i + 18),
            );
        }
    }
    match phase {
        "war" => {
            // They're soldiers. They went up the ladders, and in the holes, and shot at each other across the gap. In the winter the snow got more of them than the other side did.
            for (x, h) in [(2., 30.), (-46., 24.), (46., 20.)] {
                s.square_pane(DARK, Vec3::new(x, h, 0.4), Vec2::Y, [2.4, 2.]);
                for e in [-0.3, 0.3] {
                    s.rod(
                        OAK,
                        Vec3::new(x + 3. + e, y, 1.6),
                        Vec3::new(x + 1. + e, h, 0.8),
                        0.07,
                    );
                }
            }
            for i in 0..s.steps(24, 16, 8) {
                let x = -60. + 5.2 * i as f32;
                s.block(
                    [142, 126, 106],
                    [x, 26. + 2. * (i % 2) as f32, 5.3, 1.4],
                    0.,
                    y + 1.,
                );
            }
            folk(
                s,
                &[(-20., 29.), (-14., 30.), (10., 29.), (18., 31.), (22., 30.)],
                y,
            );
        }
        "comici" => {
            // Three of them, three days, and two nights sitting on a bit of string.
            for (k, h) in [44., 58., 71.].into_iter().enumerate() {
                let q = Vec3::new(4. + 1.4 * k as f32, h, 0.9 + 0.012 * h);
                s.beam([92, 72, 56], q, q + Vec3::new(0., 1., 0.), 0.26);
                s.boulder([206, 166, 132], Vec2::new(q.x, q.z), h + 1.4, 0.24);
                if k > 0 {
                    s.rod(
                        [226, 214, 186],
                        q,
                        Vec3::new(4. + 1.4 * (k as f32 - 1.), h - 13., 0.9 + 0.012 * (h - 13.)),
                        0.05,
                    );
                }
            }
            folk(s, &[(6., 34.), (8., 35.), (10., 34.)], y);
        }
        _ => {
            folk(
                s,
                &[(-10., 34.), (-8., 35.), (6., 33.), (20., 36.), (34., 34.)],
                y,
            );
            s.girder(
                [206, 196, 172],
                1.4,
                Vec3::new(-94., y + 0.2, 36.),
                Vec3::new(94., y + 0.2, 34.),
                [0.3, 0.3],
            );
            s.block([186, 172, 146], [66., 26., 12., 8.], 0., 6.);
            s.ridged([112, 72, 56], [66., 26., 12.8, 8.8], 6., 2.8);
        }
    }
}

/// The Great Falls of Gavarnie. It's a theatre, and the only thing on is water.
pub(super) fn gavarnie(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    let c: Colour = [152, 142, 132];
    s.block([132, 152, 96], [0., 26., 170., 72.], 0., y);
    // The walls go round like seats, in three goes, with snow on each. The way out's at +z.
    let n = s.steps(17, 13, 8);
    for k in 0..4 {
        let r = 58. + 10. * k as f32;
        let [lo, hi] = [[0., 34.], [34., 66.], [66., 92.], [92., 110.]][k];
        for i in 0..n {
            let a = PI + PI * (i as f32 + 0.5) / n as f32;
            let v = Vec2::from_angle(a);
            let up = hi - 4. * odd(i + 5 * k);
            s.placed(Vec2::new(0., 24.) + (r + 14.) * v, a, |s| {
                s.block(
                    tone(c, (22. * odd(i + k)) as i32 - 11),
                    [0., 0., 28., PI * (r + 14.) / n as f32 + 5.4],
                    if k == 0 { 0. } else { lo - 6. },
                    up,
                );
                s.block(
                    SNOW,
                    [-8., 0., 9., PI * (r + 6.) / n as f32 + 3.],
                    up,
                    up + 0.6,
                );
            });
        }
    }
    // It comes down, and has a sit, and then it comes down again. Four hundred and twenty-two metres. It's only allowed eighty here.
    let water: Colour = [226, 238, 246];
    for i in 0..s.steps(9, 6, 3) {
        let e = 0.7 * i as f32 - 2.4;
        s.beam(
            water,
            Vec3::new(-14. + e, 90., -43.6),
            Vec3::new(-14. + 1.5 * e, 66., -43.),
            0.42,
        );
        s.beam(
            water,
            Vec3::new(-14. + e, 66.4, -34.2),
            Vec3::new(-14. + 1.7 * e, 0.8, -31.),
            0.5,
        );
    }
    for i in 0..s.steps(7, 5, 3) {
        s.boulder(
            [238, 244, 248],
            Vec2::new(-20. + 2.2 * i as f32, -29.),
            1.,
            1.6 + odd(i),
        );
    }
    let mut from = Vec3::new(-14., y + 0.1, -27.);
    for i in 1..=s.steps(10, 7, 4) {
        let t = i as f32 / s.steps(10, 7, 4) as f32;
        let to = Vec3::new(
            -14. + 22. * t + 5. * (7. * t).sin(),
            y + 0.1,
            -27. + 88. * t,
        );
        s.girder(POND, 3., from, to, [0.3, 0.3]);
        from = to;
    }
    if phase == "hugo" {
        let p = Vec2::new(-26., 34.);
        s.block([122, 92, 72], [p.x, p.y, 1.5, 0.5], y + 0.8, y + 1.3);
        s.block([122, 92, 72], [p.x + 1., p.y, 0.5, 0.24], y + 1.2, y + 1.6);
        for (a, b) in [(-0.6, -0.18), (-0.6, 0.18), (0.6, -0.18), (0.6, 0.18)] {
            s.rod(
                [122, 92, 72],
                point(p + Vec2::new(a, b), y),
                point(p + Vec2::new(a, b), y + 0.9),
                0.06,
            );
        }
        folk(s, &[(-26., 34.)], y + 1.1);
        folk(s, &[(-24., 34.)], y);
    } else {
        folk(
            s,
            &[(-26., 34.), (-24., 35.), (12., 20.), (-6., -4.), (-4., -5.)],
            y,
        );
    }
    for i in 0..s.steps(16, 11, 5) {
        let p = Vec2::new(-64. + 128. * odd(i), 30. + 28. * odd(i + 16));
        if (p.x - 6.).abs() > 14. {
            s.post(
                [72, 98, 66],
                p,
                &[
                    (0.3, 0.4),
                    (0.3, 1.6),
                    (2.1, 1.8),
                    (1.2, 6.),
                    (0., 10. + 3. * odd(i)),
                ],
                7,
            );
        }
    }
}

/// Martin's Hole. The mountain's upside down, with the old bit on top, and it's got a hole in. The sun looks through it four times a year, at a church.
pub(super) fn martin(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([146, 146, 136], [0., 0., 150., 60.], 0., y);
    let (young, line, old): (Colour, Colour, Colour) =
        ([122, 112, 102], [222, 202, 156], [104, 112, 108]);
    let n = s.steps(18, 13, 9);
    for i in 0..n {
        let x = -72. + 144. * (i as f32 + 0.5) / n as f32;
        let w = 144. / n as f32 + 0.04;
        let hi = 46. + 16. * (0.11 * x).sin().abs() + 8. * odd(i);
        let deep = 24. - 5. * odd(i + 7);
        let hole = (x - 6.).abs() < 9.4;
        let under = tone(young, (18. * odd(i)) as i32 - 9);
        if hole {
            let half = (9.6f32.powi(2) - (x - 6.).powi(2)).max(1.).sqrt();
            s.block(under, [x, 0., w, deep], 0., 22. - 0.9 * half);
            s.block(under, [x, 0., w, deep], 22. + 0.9 * half, 34.);
        } else {
            s.block(under, [x, 0., w, deep], 0., 34.);
        }
        // That line. It's dead straight, and it goes for miles. The top half slid here from somewhere else, and it was in no hurry.
        s.block(line, [x, 0., w, deep + 0.7], 34., 35.6);
        s.block(
            tone(old, (18. * odd(i + 3)) as i32 - 9),
            [x, 0., w, deep - 3.],
            35.6,
            hi,
        );
        s.taper(
            tone(old, -6),
            [x, 0., w, deep - 3.],
            hi,
            hi + 7. * odd(i + 21) + 1.,
            [0.4 * w, 5.],
        );
        s.boulder(
            tone(young, -8),
            Vec2::new(x, 17. + 6. * odd(i + 2)),
            0.6,
            1.6 + 1.8 * odd(i + 5),
        );
    }
    s.taper(old, [-43., 0., 10., 18.], 35., 77.4, [2., 4.]);
    if phase == "spear" {
        s.beam(OAK, Vec3::new(5., 20., 16.), Vec3::new(6., 21.6, 10.), 0.09);
        folk(s, &[(-8., 26.), (17., 25.)], y);
        for i in 0..5 {
            sheep(s, Vec2::new(8. + 2.4 * i as f32, 24. + 3. * odd(i)), y);
        }
    } else {
        let gold: Colour = [252, 232, 152];
        s.beam(gold, Vec3::new(4., 25., -28.), Vec3::new(8., 18., 28.), 0.5);
        s.beam(
            gold,
            Vec3::new(2., 23., -28.),
            Vec3::new(6., 16.4, 28.),
            0.5,
        );
        folk(s, &[(4., 26.), (6., 27.), (8., 25.)], y);
    }
}

/// Manpupuner. Six giants, and one more. They were coming to do something awful, and a man banged a drum at them.
pub(super) fn seven(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let winter = phase == "winter";
    let y = 0.7;
    let ground: Colour = if winter { SNOW } else { [136, 146, 96] };
    s.block(ground, [0., 0., 190., 90.], 0., y);
    let c: Colour = [142, 136, 126];
    // They're fatter at the top than the bottom. That's how you know they weren't built.
    for (i, (x, z, h)) in [
        (-66., 4., 34.),
        (-20., -8., 38.),
        (-6., 6., 32.),
        (10., -6., 42.),
        (26., 5., 36.),
        (42., -5., 33.),
        (60., 6., 30.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let n = s.steps(9, 7, 5);
        let r = 4.6 + 1.2 * odd(i);
        let line = [
            (1.3, 0.),
            (0.8, 0.12),
            (0.86, 0.4),
            (1.14, 0.66),
            (1.02, 0.86),
            (0.5, 1.),
        ];
        for k in 0..5 {
            let [a, b] = [line[k], line[k + 1]];
            s.placed(p, 0.3 * odd(i + k), |s| {
                s.post(
                    tone(c, [0, -8, 6, -4, 3][k]),
                    Vec2::ZERO,
                    &[(r * a.0, h * a.1), (r * b.0, h * b.1)],
                    n,
                )
            });
        }
        if winter {
            s.boulder(SNOW, p, h - 0.3, 0.42 * r);
            s.block(SNOW, [x - 0.9 * r, z, 0.8, r], 0.5 * h, 0.9 * h);
        }
        for j in 0..s.steps(6, 4, 2) {
            let v = Vec2::from_angle(TAU * odd(j + 6 * i));
            s.boulder(
                tone(c, -12),
                p + (r + 2. + 3. * odd(j)) * v,
                0.6,
                0.7 + 0.8 * odd(j + i),
            );
        }
    }
    if phase == "drum" {
        // Him with the drum. He's called Yallingner, and he turned himself as well, by accident. He's the one on his own.
        let p = Vec2::new(-52., 16.);
        folk(s, &[(p.x, p.y)], y);
        s.post(
            [206, 172, 122],
            p + Vec2::new(0.6, 0.),
            &[(0.42, y + 0.9), (0.42, y + 1.1)],
            12,
        );
        for i in 0..4 {
            deer(s, Vec2::new(-64. + 5. * i as f32, 24. + 3. * odd(i)), y, i);
        }
    } else if winter {
        folk(s, &[(-30., 22.), (-28., 23.)], y);
        for e in [-0.1, 0.1] {
            s.beam(
                [206, 72, 52],
                Vec3::new(-31., y + 0.04, 22. + e),
                Vec3::new(-29.2, y + 0.04, 22. + e),
                0.04,
            );
        }
    } else {
        folk(s, &[(-30., 22.), (-28., 23.), (14., 18.)], y);
    }
}
