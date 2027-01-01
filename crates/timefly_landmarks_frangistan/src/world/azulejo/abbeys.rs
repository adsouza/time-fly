//! The big ones. Every one of them's a promise somebody made when they were frightened.
use super::*;

/// The Monastery of Batalha. It means battle. They won it, so they were at it for a hundred and thirty years.
pub(super) fn batalha(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let c = if phase == "begun" {
        tone(GOLD, 12)
    } else {
        GOLD
    };
    s.block(FLAGS, [0., -16., 132., 104.], 0., 0.62);
    // The church: thin and very high, as if it's holding its breath. The front's at -x.
    let (x0, l) = (-42., 66.);
    let mid = x0 + 0.5 * l;
    let done = phase != "begun";
    let hi = if done { 32.4 } else { 14. };
    s.block(c, [mid, 0., l, 9.], 0., hi);
    for e in [-1., 1.] {
        s.block(
            tone(c, -6),
            [mid, 7.8 * e, l, 6.6],
            0.,
            if done { 17. } else { 9. },
        );
        for i in 0..8 {
            let x = x0 + 4.4 + 8.2 * i as f32;
            s.block(c, [x, 11.6 * e, 1.3, 1.6], 0., if done { 18.6 } else { 9. });
            if done {
                spike(s, c, Vec2::new(x, 11.6 * e), 18.6, 4.6);
                s.beam(
                    c,
                    Vec3::new(x, 18., 11. * e),
                    Vec3::new(x, 24.6, 4.5 * e),
                    0.34,
                );
                s.light(
                    [72, 86, 122],
                    Vec3::new(x + 4.1, 19.6, 4.54 * e),
                    Vec2::new(0., e),
                    [2.2, 9.],
                    true,
                );
                spike(s, c, Vec2::new(x, 4.4 * e), 32.4, 3.);
            }
            s.light(
                [72, 86, 122],
                Vec3::new(x + 4.1, 4., 11.14 * e),
                Vec2::new(0., e),
                [2.4, 4.6],
                true,
            );
        }
    }
    if done {
        s.block(tone(c, -10), [mid, 0., l - 1., 8.4], 32.4, 32.6);
        // A door fifteen metres high, with seventy-eight people round it. They're all somebody.
        s.light(
            tone(c, -26),
            Vec3::new(x0 - 0.06, y, 0.),
            Vec2::NEG_X,
            [7.4, 15.],
            true,
        );
        s.light(
            OAK,
            Vec3::new(x0 - 0.1, y, 0.),
            Vec2::NEG_X,
            [3.6, 7.4],
            true,
        );
        s.light(
            [92, 102, 142],
            Vec3::new(x0 - 0.06, 18., 0.),
            Vec2::NEG_X,
            [5.6, 10.],
            true,
        );
        for e in [-5., 5.] {
            s.block(c, [x0, e, 1.8, 1.6], 0., 33.);
            spike(s, c, Vec2::new(x0, e), 33., 5.);
        }
        // The Founder's Chapel. King John's in here with Philippa, who came from Lancaster. They're holding hands. They've been holding hands since 1434.
        let p = Vec2::new(-31., 21.4);
        s.block(c, [p.x, p.y, 19.4, 19.4], 0., 10.4);
        s.post(c, p, &[(6., 10.4), (6., 19.)], 8);
        for k in 0..8 {
            let v = Vec2::from_angle(TAU * k as f32 / 8.);
            spike(s, c, p + 6. * v, 19., 3.4);
        }
        for v in WAYS {
            s.light([72, 86, 122], point(p + 9.74 * v, 2.6), v, [5., 6.4], true);
        }
        // The chapter house. It hasn't got a post in the middle, and it fell in twice. The builder slept under it, to show them.
        s.block(c, [15., -22., 21., 21.], 0., 12.4);
        s.block(tone(c, -10), [15., -22., 19.6, 19.6], 12.4, 12.8);
        // The square garden, with a walk round it.
        for (x, z, a, b) in [
            (-20., -13.8, 50., 5.),
            (-20., -52., 50., 5.),
            (-42.6, -33., 5., 36.),
            (2.4, -33., 5., 36.),
        ] {
            s.block(tone(c, -4), [x, z, a, b], 0., 6.6);
        }
        s.block(TURF, [-20., -33., 40., 33.4], 0., 0.7);
        for t in along(38., s.steps(8, 6, 3)) {
            s.light(
                DARK,
                Vec3::new(-20. + t, y, -16.34),
                Vec2::NEG_Y,
                [3.2, 4.8],
                true,
            );
            s.light(
                DARK,
                Vec3::new(-20. + t, y, -49.46),
                Vec2::Y,
                [3.2, 4.8],
                true,
            );
        }
    } else {
        for i in 0..s.steps(9, 6, 3) {
            let x = x0 + 7. * i as f32;
            for e in [-13.4, 13.4] {
                s.rod(OAK, Vec3::new(x, 0.4, e), Vec3::new(x, 15., e), 0.12);
            }
        }
        for h in [5., 9., 13.] {
            for e in [-13.4, 13.4] {
                s.beam(OAK, Vec3::new(x0, h, e), Vec3::new(x0 + 56., h, e), 0.12);
            }
        }
        for i in 0..14 {
            s.block(
                GOLD,
                [-50. + 5. * odd(i), -26. + 3.6 * i as f32, 1.6, 1.1],
                0.,
                1. + odd(i + 4),
            );
        }
    }
    if done {
        // The chapels they never finished. It's eight sides, and there's no lid. He was going to have it perfect.
        let p = Vec2::new(40., 0.);
        let n = 8;
        for k in 0..n {
            let a = TAU * (k as f32 + 0.5) / n as f32;
            let v = Vec2::from_angle(a);
            s.placed(p + 13.4 * v, a, |s| {
                s.block(c, [0., 0., 8., 9.8], 0., 13.);
                s.block(tone(c, -10), [0., 0., 7., 8.8], 13., 13.4);
                s.light(
                    [72, 86, 122],
                    Vec3::new(4.04, 3., 0.),
                    Vec2::X,
                    [2.6, 7.],
                    true,
                );
            });
            let w = Vec2::from_angle(TAU * k as f32 / n as f32);
            // Seven great big legs, holding up nothing.
            s.post(
                c,
                p + 10.4 * w,
                &[
                    (1.7, 0.),
                    (1.6, 18.),
                    (1.9, 18.4),
                    (1.7, 19.4 + 1.6 * odd(k)),
                ],
                8,
            );
        }
    }
    if phase == "french" {
        s.post(
            [232, 132, 52],
            Vec2::new(-20., -52.),
            &[(2., 6.6), (1.2, 9.), (0., 11.5)],
            7,
        );
        for k in 0..4 {
            s.boulder(
                [92, 86, 84],
                Vec2::new(-20. + 2. * k as f32, -52. + k as f32),
                12. + 3. * k as f32,
                1.6 + 0.7 * k as f32,
            );
        }
        for i in 0..s.steps(10, 7, 4) {
            s.boulder(
                GOLD,
                Vec2::new(-50. - 3. * odd(i), 8. + 2.6 * i as f32),
                0.7,
                0.5 + 0.4 * odd(i),
            );
        }
    }
    folk(
        s,
        &[(-52., 2.), (-54., -3.), (-53., 4.), (-50., -7.), (-58., 1.)],
        y,
    );
}

/// The Convent of Christ, Tomar. The church is round so you could go to it on a horse, and not have to back out.
pub(super) fn tomar(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([186, 172, 136], [-16., 0., 96., 74.], 0., 0.62);
    let c: Colour = [212, 190, 146];
    // Sixteen sides. The middle's got eight, and it sticks out of the top.
    let ring = |r: f32| {
        (0..16)
            .map(|k| r * Vec2::from_angle(TAU * (k as f32 + 0.5) / 16.))
            .collect::<Vec<_>>()
    };
    s.polygon(c, &ring(12.), 0., 15.);
    s.polygon(tone(c, -10), &ring(11.4), 15., 15.6);
    s.post(c, Vec2::ZERO, &[(5.4, 15.), (5.4, 21.)], 8);
    s.post(tone(c, -14), Vec2::ZERO, &[(5.6, 21.), (0., 23.4)], 8);
    for k in 0..16 {
        let v = Vec2::from_angle(TAU * k as f32 / 16.);
        let w = Vec2::from_angle(TAU * (k as f32 + 0.5) / 16.);
        s.placed(12.2 * w, w.to_angle(), |s| {
            s.block(c, [0., 0., 1.6, 1.3], 0., 15.8)
        });
        if k % 2 == 0 {
            s.light(DARK, point(11.82 * v, 8.6), v, [1.2, 3.], true);
        }
        s.merlons(
            c,
            [
                12. * w,
                12. * Vec2::from_angle(TAU * (k as f32 + 1.5) / 16.),
            ],
            15.8,
            1.7,
            [0.9, 1.1, 0.6],
        );
    }
    s.block(c, [3.4, -11.4, 4.4, 4.2], 15., 24.);
    s.light(
        DARK,
        Vec3::new(5.64, 18.6, -11.4),
        Vec2::X,
        [1.6, 3.6],
        true,
    );
    s.boulder(COPPER, Vec2::new(3.4, -11.4), 24., 0.7);
    if phase == "siege" {
        for i in 0..s.steps(14, 10, 5) {
            // It's the Moors. There's so many they've had to take turns. It lasted six days, and then they'd got a tummy bug.
            let p = Vec2::new(-50. + 5. * odd(i), -30. + 4.4 * i as f32);
            s.post(WHITE, p, &[(1.9, 0.5), (1.6, 1.4), (0., 3.4)], 8);
            folk(s, &[(p.x + 3., p.y + 1.)], y);
        }
        for i in 0..5 {
            let p = Vec2::new(16. + 3. * odd(i), -12. + 6. * i as f32);
            horse(s, p, y);
        }
    } else {
        // The other half: they'd been to India by then, and they wanted everybody to know.
        let (x, l, w) = (-24., 26., 13.);
        s.block(tone(c, 8), [x, 0., l, w], 0., 19.);
        for e in [-1., 1.] {
            for i in 0..4 {
                let px = x - 0.5 * l + 1. + 8. * i as f32;
                s.block(tone(c, 8), [px, 7.1 * e, 1.7, 1.7], 0., 19.6);
                spike(s, c, Vec2::new(px, 7.1 * e), 19.6, 4.4);
            }
            s.merlons(
                tone(c, 8),
                [Vec2::new(x - 13., 6.3 * e), Vec2::new(x + 13., 6.3 * e)],
                19.,
                2.,
                [1.2, 1.3, 0.5],
            );
        }
        // The window. It's got ropes on, and corks, and seaweed, and an old man at the bottom holding it all up. He's the one who made it.
        let f = x - 0.5 * l;
        s.block(tone(c, -22), [f - 0.2, 0., 0.8, 5.4], 4.6, 12.);
        s.square_pane(
            [54, 56, 66],
            Vec3::new(f - 0.62, 6.4, 0.),
            Vec2::NEG_X,
            [1.8, 3.8],
        );
        for e in [-1., 1.] {
            for k in 0..s.steps(9, 6, 3) {
                s.boulder(
                    tone(c, -16 + 9 * (k % 2) as i32),
                    Vec2::new(f - 0.8, 2.2 * e),
                    4.8 + 0.86 * k as f32,
                    0.52,
                );
            }
            s.beam(
                tone(c, -30),
                Vec3::new(f - 0.9, 5., 2.8 * e),
                Vec3::new(f - 0.9, 11.6, 2.8 * e),
                0.24,
            );
        }
        s.boulder(tone(c, -14), Vec2::new(f - 1., 0.), 4.4, 0.7);
        s.post(
            tone(c, -30),
            Vec2::new(f - 0.7, 0.),
            &[(0.3, 12.), (0.3, 14.), (0., 14.4)],
            6,
        );
        s.light(
            [72, 82, 112],
            Vec3::new(f - 0.05, 14.4, 0.),
            Vec2::NEG_X,
            [3., 3.4],
            true,
        );
        // The cloisters. There are eight of them. You could be lost for days and still be in a cloister.
        for (cx, cz, a) in [(-24., 24., 26.), (4., 26., 22.), (-50., 22., 22.)] {
            for (dx, dz, p, q) in [
                (0., 0.5, 1., 0.16),
                (0., -0.5, 1., 0.16),
                (0.5, 0., 0.16, 1.),
                (-0.5, 0., 0.16, 1.),
            ] {
                let plan = [
                    cx + dx * a,
                    cz + dz * a * 0.8,
                    a * p + 0.16 * a * (1. - p),
                    a * 0.8 * q + 0.1 * a * (1. - q),
                ];
                s.block([222, 206, 170], plan, 0., 8.6);
                glaze(s, Some(c), plan, &[1.6, 5.2], [1.5, 2.4, 3.8]);
            }
            s.block(FLAGS, [cx, cz, 0.8 * a, 0.62 * a], 0., 0.7);
            s.post(
                GRANITE,
                Vec2::new(cx, cz),
                &[
                    (1.4, y),
                    (1.4, y + 0.8),
                    (0.3, y + 0.9),
                    (0.3, y + 1.9),
                    (0., y + 2.),
                ],
                8,
            );
        }
        folk(
            s,
            &[(-42., -4.), (-44., -3.), (-46., 1.), (-43., 3.), (17., 2.)],
            y,
        );
    }
    s.block([172, 152, 116], [18., -30., 26., 3.], 0., 7.);
    s.merlons(
        [172, 152, 116],
        [Vec2::new(5., -30.), Vec2::new(31., -30.)],
        7.,
        2.4,
        [1.4, 1.4, 1.],
    );
    for i in 0..4 {
        tree(
            s,
            Vec2::new(-58. + 26. * i as f32, -33.),
            7. + 3. * odd(i),
            i,
        );
    }
}

/// A horse, with a knight on it, and a cross on him.
fn horse(s: &mut Site, p: Vec2, y: f32) {
    let c: Colour = [122, 92, 72];
    s.block(c, [p.x, p.y, 1.7, 0.56], y + 0.9, y + 1.5);
    s.beam(
        c,
        point(p + Vec2::new(-0.7, 0.), y + 1.4),
        point(p + Vec2::new(-1.2, 0.), y + 2.),
        0.18,
    );
    s.block(c, [p.x - 1.4, p.y, 0.55, 0.24], y + 1.85, y + 2.15);
    for (a, b) in [(-0.7, -0.2), (-0.7, 0.2), (0.7, -0.2), (0.7, 0.2)] {
        s.rod(
            c,
            point(p + Vec2::new(a, b), y),
            point(p + Vec2::new(a, b), y + 1.),
            0.08,
        );
    }
    s.post(
        WHITE,
        p,
        &[(0.36, y + 1.4), (0.26, y + 2.3), (0., y + 2.4)],
        7,
    );
    s.boulder([172, 176, 182], p, y + 2.5, 0.2);
    s.block(
        [186, 42, 42],
        [p.x - 0.32, p.y, 0.06, 0.1],
        y + 1.6,
        y + 2.2,
    );
}

/// Alcobaça. A king and his girl are in here, lying with their feet touching, so when they wake up it's the first thing they'll see.
pub(super) fn alcobaca(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let c: Colour = [226, 210, 172];
    s.block(FLAGS, [0., -6., 150., 112.], 0., 0.62);
    // A hundred and six metres, and it's nearly all up. The monks weren't allowed anything pretty, so they had tall.
    let (l, x) = (106., 0.);
    s.block(c, [x, 0., l - 12., 17.], 0., 20.4);
    s.ridged(TILE, [x, 0., l - 12., 17.6], 20.4, 3.4);
    s.block(c, [22., 0., 14., 50.], 0., 20.4);
    s.placed(Vec2::new(22., 0.), 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 50.6, 14.6], 20.4, 3.3)
    });
    s.post(
        c,
        Vec2::new(46., 0.),
        &[(9., 0.), (9., 19.), (0., 21.6)],
        s.steps(18, 12, 8),
    );
    for e in [-1., 1.] {
        for i in 0..9 {
            let px = -42. + 7. * i as f32;
            s.block(c, [px, 9.2 * e, 1.2, 1.4], 0., 18.);
            s.light(
                DARK,
                Vec3::new(px + 3.5, 10.6, 8.54 * e),
                Vec2::new(0., e),
                [1.4, 6.],
                true,
            );
        }
    }
    let front = -47.;
    let built = phase != "new";
    if built {
        // The front's from later on. They'd been let have pretty by then.
        s.block([236, 226, 200], [front - 1., 0., 5., 21.], 0., 25.);
        s.light(
            [92, 102, 132],
            Vec3::new(front - 3.54, 13., 0.),
            Vec2::NEG_X,
            [5.4, 5.6],
            true,
        );
        for e in [-1., 1.] {
            s.block([236, 226, 200], [front - 1., 8.2 * e, 5.4, 5.], 25., 33.);
            s.light(
                DARK,
                Vec3::new(front - 3.74, 27., 8.2 * e),
                Vec2::NEG_X,
                [1.8, 4.],
                true,
            );
            dome(
                s,
                [236, 226, 200],
                Vec2::new(front - 1., 8.2 * e),
                2.5,
                33.,
                3.,
            );
            spike(s, [236, 226, 200], Vec2::new(front - 1., 8.2 * e), 35.6, 4.);
            s.block(WHITE, [front + 2., 40. * e, 10., 58.], 0., 11.);
            s.placed(Vec2::new(front + 2., 40. * e), 0.5 * PI, |s| {
                s.ridged(TILE, [0., 0., 58.6, 10.6], 11., 2.4)
            });
            for t in along(52., s.steps(12, 9, 5)) {
                for h in [2., 6.6] {
                    s.square_pane(
                        DARK,
                        Vec3::new(front - 3.04, h, 40. * e + t),
                        Vec2::NEG_X,
                        [1.4, 2.2],
                    );
                }
            }
        }
        climb(s, FLAGS, [front - 6., 0., 6., 14.], [0.6, 2.6], Vec2::X, 8);
    } else {
        s.block(c, [front, 0., 1., 17.], 20., 24.);
    }
    s.light(
        OAK,
        Vec3::new(
            if built { front - 3.56 } else { front - 0.54 },
            if built { 2.6 } else { y },
            0.,
        ),
        Vec2::NEG_X,
        [3.4, 6.],
        true,
    );
    // The cloister, and the kitchen. The kitchen's got a river in it, and the fish came in by themselves.
    for (px, pz, a, b) in [
        (-14., -12.4, 50., 6.),
        (-14., -54., 50., 6.),
        (-36., -33., 6., 36.),
        (8., -33., 6., 36.),
    ] {
        s.block(c, [px, pz, a, b], 0., 9.4);
        s.block(TILE, [px, pz, a, b], 9.4, 9.9);
    }
    s.block(TURF, [-14., -33., 38., 35.], 0., 0.7);
    for t in along(36., s.steps(8, 6, 3)) {
        s.light(
            DARK,
            Vec3::new(-14. + t, y, -15.44),
            Vec2::NEG_Y,
            [3., 5.],
            true,
        );
        s.light(
            DARK,
            Vec3::new(-14. + t, y, -50.96),
            Vec2::Y,
            [3., 5.],
            true,
        );
    }
    s.block(WHITE, [-24., -60., 14., 11.], 0., 16.);
    s.taper(WHITE, [-24., -60., 7., 6.], 16., 27., [4., 3.4]);
    if phase == "kitchen" {
        for k in 0..3 {
            s.boulder(
                [172, 168, 166],
                Vec2::new(-24. + 1.4 * k as f32, -60.),
                28.4 + 2.6 * k as f32,
                1.3 + 0.6 * k as f32,
            );
        }
        s.block(POND, [-24., -62.5, 2., 3.], 0.3, 0.9);
        for i in 0..4 {
            s.boulder(
                [126, 142, 156],
                Vec2::new(-24. + 0.4 * odd(i), -62.8 + 0.5 * i as f32 - 1.),
                1.,
                0.2,
            );
        }
    }
    if phase == "new" {
        for i in 0..6 {
            // White monks. They didn't talk. They did it all with their hands, even 'pass the salt'.
            let p = Vec2::new(-56. - 1.8 * i as f32, 3. * odd(i));
            s.post(WHITE, p, &[(0.4, y), (0.24, y + 1.4), (0., y + 1.5)], 7);
            s.boulder([206, 166, 136], p, y + 1.6, 0.17);
        }
    } else {
        folk(
            s,
            &[(-58., 3.), (-60., -4.), (-59., 6.), (-62., 1.), (-61., -9.)],
            y,
        );
    }
}

/// The Palace of Mafra. The King wanted a baby, and he said if he got one he'd build a small monastery. He got one.
pub(super) fn mafra(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let c: Colour = [232, 212, 166];
    let lime: Colour = [240, 230, 204];
    s.block(FLAGS, [0., 0., 240., 240.], 0., 0.62);
    let going = phase == "building";
    let tall = if going { 12. } else { 22. };
    // Two hundred and twenty metres of front, at -x, and it goes back just as far.
    for e in [-1., 1.] {
        s.block(c, [-96., 62. * e, 18., 88.], 0., tall);
        s.block(
            c,
            [0., 97. * e, 176., 14.],
            0.,
            if going { 8. } else { 20. },
        );
        if !going {
            glaze(
                s,
                None,
                [0., 97. * e, 176., 14.],
                &[2., 8.6, 14.6],
                [1.7, 3., 6.4],
            );
            s.placed(Vec2::new(-96., 58. * e), 0.5 * PI, |s| {
                s.ridged(TILE, [0., 0., 80., 18.6], 22., 3.4)
            });
            s.ridged(TILE, [0., 97. * e, 176., 14.6], 20., 2.8);
            // The ends are fat towers with a bulgy hat on.
            s.block(tone(c, -8), [-98., 100. * e, 26., 24.], 0., 28.);
            dome(s, [122, 116, 112], Vec2::new(-98., 100. * e), 11., 28., 10.);
            s.block(lime, [-98., 100. * e, 4., 4.], 37., 41.);
        }
        for t in along(80., s.steps(16, 11, 6)) {
            for h in [2., 9.4, 15.8] {
                if h + 3. < tall {
                    // There's four thousand seven hundred doors and windows. They've done one each, twice, and they still haven't cleaned them.
                    s.square_pane(
                        [92, 106, 122],
                        Vec3::new(-105.04, h, 62. * e + t),
                        Vec2::NEG_X,
                        [1.9, 3.4],
                    );
                }
            }
        }
    }
    if !going {
        for (plan, hi) in [([92., 0., 14., 194.], 20.), ([20., 0., 12., 180.], 18.)] {
            s.block(c, plan, 0., hi);
            glaze(s, None, plan, &[2., 7.6, 13.2], [1.7, 3., 6.4]);
        }
        s.placed(Vec2::new(92., 0.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 194., 14.6], 20., 2.8)
        });

        s.placed(Vec2::new(20., 0.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 180., 12.6], 18., 2.4)
        });
    }
    // The church in the middle, as if somebody'd put it down there and the palace had grown on it.
    s.block(
        lime,
        [-68., 0., 63., 17.6],
        0.,
        if going { 16. } else { 23. },
    );
    s.block(
        lime,
        [-48., 0., 17., 46.],
        0.,
        if going { 14. } else { 22. },
    );
    s.block(
        lime,
        [-101., 0., 12., 34.],
        0.,
        if going { 18. } else { 27. },
    );
    let f = -107.;
    for i in 0..3 {
        s.light(
            DARK,
            Vec3::new(f - 0.04, y, 6. * (i as f32 - 1.)),
            Vec2::NEG_X,
            [3.4, 7.6],
            true,
        );
    }
    for e in [-1., 1.] {
        for k in [3., 9.6] {
            s.post(lime, Vec2::new(f - 0.8, k * e), &[(0.8, y), (0.7, 13.)], 10);
        }
    }
    s.block(lime, [f - 0.6, 0., 2.4, 23.], 13., 14.4);
    if going {
        for i in 0..s.steps(40, 24, 9) {
            // Forty-five thousand men. That's not a joke, that's a town. And seven thousand soldiers, so they'd stay.
            let p = Vec2::new(
                -116. + 26. * odd(i) + if i % 2 == 0 { 0. } else { 60. },
                -88. + 176. * odd(i + 50),
            );
            if (p.x < -108.) || (p.y.abs() > 26. && p.y.abs() < 86. && p.x > -84.) {
                folk(s, &[(p.x, p.y)], y);
            }
        }
        for e in [-12., 12.] {
            s.rod(OAK, Vec3::new(-88., 16., e), Vec3::new(-88., 40., e), 0.3);
            s.beam(OAK, Vec3::new(-88., 38., e), Vec3::new(-104., 34., e), 0.24);
            s.rod(
                OAK,
                Vec3::new(-104., 34., e),
                Vec3::new(-104., 24., e),
                0.05,
            );
            s.block(c, [-104., e, 2.4, 1.6], 22.6, 24.);
        }
    } else {
        s.gabled(lime, [-101., 0., 12., 14.], [27., 33.]);
        for e in [-1., 1.] {
            let p = Vec2::new(-101., 12.4 * e);
            s.block(lime, [p.x, p.y, 9.4, 9.4], 27., 42.);
            s.block(tone(lime, -14), [p.x, p.y, 10.4, 10.4], 41., 42.);
            s.post(lime, p, &[(4.2, 42.), (4., 54.)], 8);
            for v in WAYS {
                s.light(DARK, point(p + 4.74 * v, 30.), v, [3., 8.], true);
                s.light(DARK, point(p + 3.92 * v, 44.), v, [2., 7.], true);
            }
            s.post(
                tone(lime, -14),
                p,
                &[
                    (4.8, 54.),
                    (4.8, 55.),
                    (3.4, 56.),
                    (3., 59.),
                    (1., 62.),
                    (0.8, 65.),
                    (0.1, 65.6),
                    (0., 68.),
                ],
                10,
            );
        }
        let p = Vec2::new(-48., 0.);
        s.post(
            lime,
            p,
            &[
                (8.6, 22.),
                (8.6, 24.),
                (7.6, 24.2),
                (7.6, 41.),
                (8.4, 41.4),
                (8.4, 42.6),
            ],
            s.steps(20, 14, 8),
        );
        for k in 0..8 {
            let v = Vec2::from_angle(TAU * k as f32 / 8.);
            s.light(DARK, point(7.56 * v + p, 27.), v, [2.4, 9.], true);
        }
        dome(s, [226, 210, 178], p, 7.6, 42.6, 13.);
        s.post(
            lime,
            p,
            &[
                (2.2, 54.8),
                (2., 61.),
                (2.3, 61.4),
                (1.4, 63.),
                (0.2, 65.),
                (0.1, 70.),
            ],
            8,
        );
        folk(
            s,
            &[
                (-112., 3.),
                (-114., -5.),
                (-113., 12.),
                (-116., 20.),
                (-115., -22.),
                (-117., 0.),
            ],
            y,
        );
        if phase == "king" {
            // The last king. He slept here, and in the morning he hadn't got a country, so he went to the seaside.
            s.block([42, 46, 56], [-115., 32., 3.4, 1.6], y + 0.7, y + 2.3);
            for (a, b) in [(-1.2, -0.9), (-1.2, 0.9), (1.2, -0.9), (1.2, 0.9)] {
                s.beam(
                    OAK,
                    Vec3::new(-115. + a, y + 0.6, 32. + b - 0.06),
                    Vec3::new(-115. + a, y + 0.6, 32. + b + 0.06),
                    0.6,
                );
            }
        }
    }
    s.block(TURF, [56., 0., 58., 170.], 0., 0.7);
    for i in 0..s.steps(10, 8, 4) {
        tree(
            s,
            Vec2::new(42. + 28. * odd(i), -72. + 16. * i as f32),
            8. + 4. * odd(i),
            i,
        );
    }
}
