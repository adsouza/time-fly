//! Penguins, and what was done about them, and what they did about that.
use super::*;

/// A king penguin, or a line of colour if it's a long way off.
fn king(s: &mut Site, p: Vec2, i: usize, lo: f32) {
    s.placed(p, TAU * odd(i + 901), |s| {
        if !s.full() {
            s.block([206, 206, 204], [0., 0., 0.4, 0.4], lo, lo + 0.9);
            return;
        }
        if i % 5 == 4 {
            // A big one that's brown and fluffy, and is a baby.
            s.taper(
                [132, 102, 76],
                [0., 0., 0.46, 0.46],
                lo,
                lo + 0.86,
                [0.22, 0.22],
            );
            return;
        }
        s.taper(
            [92, 104, 122],
            [-0.05, 0., 0.3, 0.36],
            lo,
            lo + 0.76,
            [0.2, 0.24],
        );
        s.taper(
            [240, 240, 236],
            [0.08, 0., 0.24, 0.3],
            lo,
            lo + 0.7,
            [0.16, 0.2],
        );
        s.block([48, 48, 54], [0., 0., 0.18, 0.18], lo + 0.74, lo + 0.94);
        s.block([236, 162, 62], [0.06, 0., 0.14, 0.2], lo + 0.68, lo + 0.76);
    });
}

/// Heard Island: a volcano with a glacier on, and nobody. The sea's at `-z`.
pub(super) fn heard(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let half = [180., 150.];
    let edge = |p: Vec2| p.y + 40. + 8. * (0.04 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let lumps = 1.4 * (0.07 * p.x).sin() * (0.08 * p.y).cos() * ease(30., 60., d);
        1.6 * ease(0., 10., d) + 1.6 * ease(20., 60., d) + lumps + 7. * ease(96., 160., d)
    };
    ground(s, half, [110, 92], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            tone([82, 112, 124], (0.2 * d.max(-60.)) as i32 + 8)
        } else if d < 28. {
            // Black sand. It was in the volcano last.
            [88, 86, 88]
        } else {
            let green = 0.5 + 0.6 * (0.09 * p.x + 0.4).sin() * (0.1 * p.y).cos();
            mix(mix([104, 100, 98], TUSSOCK, green), SNOW, 0.3 * y - 2.)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let seals = if phase == "sealers" { 5 } else { 30 };
    for i in 0..seals {
        let p = Vec2::new(-110. + 220. * odd(i + 11), -30. + 20. * odd(i + 111));
        if edge(p) > 3. {
            slug(s, p, TAU * odd(i + 211), hi(p), 2.4 + 2.2 * odd(i + 311));
        }
    }
    let kings = match phase {
        "quiet" => 460,
        "back" => 900,
        "left" => 120,
        _ => 20,
    };
    for i in 0..s.steps(kings, kings / 2, 0) {
        let a = Vec2::from_angle(TAU * odd(i + 21)) * odd(i + 1021).sqrt();
        let p = Vec2::new(78., -4.) + a * Vec2::new(46., 24.);
        if edge(p) > 3. {
            king(s, p, i, hi(p));
        }
    }
    match phase {
        "sealers" => {
            for (x, z) in [(-20., 4.), (-6., 8.)] {
                let y = hi(Vec2::new(x, z));
                // It's half a hole. The wind can't find it.
                s.block(ROCK, [x, z, 7., 5.], y - 1., y + 1.3);
                s.ridged([122, 112, 92], [x, z, 7.4, 5.4], y + 1.2, 1.2);
                pane(s, SOOT, Vec3::new(x, y, z + 2.5), Vec2::Y, [0.8, 1.2]);
            }
            for (i, x) in [-34., -31.].into_iter().enumerate() {
                let p = Vec2::new(x, -8. + i as f32);
                let y = hi(p);
                s.block([132, 82, 66], [p.x, p.y, 2.2, 2.2], y - 0.4, y + 0.8);
                s.post(
                    SOOT,
                    p,
                    &[(0.6, y + 0.6), (0.9, y + 1.2), (0.84, y + 1.7)],
                    9,
                );
            }
            for i in 0..26 {
                let p = Vec2::new(-26. + 0.9 * (i % 9) as f32, -14. + 0.9 * (i / 9) as f32);
                barrel(s, [142, 112, 82], p, hi(p));
            }
            folk(
                s,
                &[(-30., -10.), (-28., -6.), (-14., -4.)],
                hi(Vec2::new(-28., -8.)),
            );
            launch(
                s,
                OAK,
                Vec2::new(-20., -34.),
                1.4,
                hi(Vec2::new(-20., -34.)),
                &[],
            );
        }
        "station" => {
            for i in 0..17 {
                let p = Vec2::new(-62. + 15. * (i % 6) as f32, 4. + 13. * (i / 6) as f32);
                let l = [6., 10., 5., 8.][i % 4];
                let c = [[196, 62, 52], [206, 178, 72], TIN, [122, 142, 102]][i % 4];
                hut(s, [c, TIN], [p.x, p.y, l, 4.6], hi(p) + 0.3, 2.4);
            }
            for x in [-70., 34.] {
                let p = Vec2::new(x, 20.);
                s.beam(SOOT, point(p, hi(p) - 0.4), point(p, hi(p) + 16.), 0.13);
                for a in [0.4, 2.5, 4.6] {
                    let q = p + 7. * Vec2::from_angle(a);
                    s.rod(SOOT, point(q, hi(q)), point(p, hi(p) + 13.), 0.03);
                }
            }
            // A balloon, for asking the weather what it's going to do.
            s.boulder([236, 226, 206], Vec2::new(24., -2.), 14., 1.4);
            s.rod(
                SOOT,
                Vec3::new(24., 13., -2.),
                Vec3::new(24., 6., -2.),
                0.03,
            );
            folk(
                s,
                &[(23., -1.), (25.4, -3.), (-10., -2.), (-30., 0.)],
                hi(Vec2::new(23., -2.)),
            );
            for i in 0..9 {
                let p = Vec2::new(4. + 2.6 * (i % 5) as f32, -10. - 2.6 * (i / 5) as f32);
                s.block([92, 78, 68], [p.x, p.y, 0.8, 0.3], hi(p) + 0.1, hi(p) + 0.6);
            }
        }
        "left" | "back" => {
            let n = if phase == "left" { 12 } else { 4 };
            for i in 0..n {
                let p = Vec2::new(-62. + 15. * (i % 6) as f32, 4. + 13. * (i / 6) as f32);
                let y = hi(p);
                let c = tone(TIN, -30);
                s.broken(
                    c,
                    [p.x, p.y, 6., 0.3],
                    y - 0.6,
                    if phase == "left" { 2.2 } else { 1. },
                );
                s.broken(c, [p.x + 3., p.y + 2.2, 0.3, 4.4], y - 0.6, 1.2);
                for k in 0..4 {
                    let q = p + Vec2::new(3. * odd(i + 9 * k) - 1., 3. * odd(i + 7 * k + 40));
                    s.block(RUST, [q.x, q.y, 1.4, 0.8], y - 0.2, y + 0.24);
                }
            }
            // Two water tanks that people sleep in, if there are any people.
            for x in [30., 35.] {
                let p = Vec2::new(x, 18.);
                s.post(
                    [206, 122, 62],
                    p,
                    &[(1.4, hi(p) - 0.3), (1.4, hi(p) + 2.1), (0., hi(p) + 2.6)],
                    12,
                );
            }
        }
        _ => {}
    }
}

/// Lusitania Bay, on Macquarie Island: kings, all the way up the beach. The sea's at `-z`.
pub(super) fn lusitania(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let half = [190., 160.];
    let edge = |p: Vec2| p.y + 44. + 7. * (0.045 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let ribs = 1. + 0.24 * (0.09 * p.x + 0.5 * (0.05 * p.y).sin()).sin();
        1.8 * ease(0., 12., d) + 62. * ease(62., 190., d) * ribs
    };
    ground(s, half, [116, 98], high, |p, _, steep| {
        let d = edge(p);
        if d < 0. {
            tone([92, 128, 132], (0.3 * d.max(-60.)) as i32 + 10)
        } else if d < 58. {
            tone([146, 138, 126], (7. * (0.3 * p.x).sin()) as i32)
        } else {
            mix([112, 136, 72], [126, 112, 96], 1.6 * steep - 1.)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    // Everybody's got exactly one flipper's width. It goes on up the hill till they run out.
    let (n, wide) = match phase {
        "quiet" => (1250, 124.),
        "works" => (700, 80.),
        "few" => (260, 34.),
        _ => (1250, 128.),
    };
    for i in 0..s.steps(n, n / 2, n / 9) {
        let p = Vec2::new((2. * odd(i + 1) - 1.) * wide, -36. + 58. * odd(i + 2501));
        let d = edge(p);
        let busy = phase == "works" && p.x.abs() < 30. && d > 14.;
        if d > 5. && d < 62. && !busy && (p / Vec2::from(half)).length() < 0.76 {
            king(s, p, i, hi(p));
        }
    }
    for i in 0..12 {
        let p = Vec2::new(-120. + 240. * odd(i + 31), -37. + 6. * odd(i + 131));
        if edge(p) > 1. {
            slug(s, p, TAU * odd(i + 231), hi(p), 3. + 1.6 * odd(i + 331));
        }
    }
    let g = 1.8 + LOW - 0.1;
    if phase != "quiet" {
        // They're for boiling. I'm not going to say what. The kings stand round them and don't look.
        let fresh = phase == "works";
        let c = if fresh { [82, 80, 82] } else { RUST };
        for (i, x) in [-9., -4.5, 0., 5.6].into_iter().enumerate() {
            if !fresh && i == 1 {
                s.beam(
                    c,
                    Vec3::new(-6.4, g + 0.9, 4.),
                    Vec3::new(-2.8, g + 0.9, 6.4),
                    0.95,
                );
                continue;
            }
            let top = g + 3.7;
            s.post(
                c,
                Vec2::new(x, 5.),
                &[
                    (1.1, g - 0.4),
                    (1.1, top),
                    (0.5, top + 0.5),
                    (0.5, top + 0.8),
                ],
                12,
            );
            s.post(
                tone(c, -14),
                Vec2::new(x, 5.),
                &[(1.18, g + 1.6), (1.18, g + 1.8)],
                12,
            );
        }
        if fresh {
            s.beam(
                c,
                Vec3::new(-14., g + 1.6, 9.),
                Vec3::new(-6., g + 1.6, 9.),
                1.3,
            );
            s.post(
                SOOT,
                Vec2::new(-14.4, 9.),
                &[(0.36, g + 1.6), (0.36, g + 9.)],
                8,
            );
            hut(s, [[142, 116, 88], TIN], [14., 12., 11., 6.], g + 0.2, 2.6);
            hut(s, [[142, 116, 88], TIN], [-22., 14., 7., 5.], g + 0.2, 2.4);
            for i in 0..36 {
                let p = Vec2::new(8. + 0.9 * (i % 12) as f32, -4. + 0.9 * (i / 12) as f32);
                barrel(s, [142, 112, 82], p, g);
            }
            for i in 0..14 {
                s.block(
                    [62, 58, 56],
                    [-20. + odd(i) * 3., 4. + 3. * odd(i + 20), 1.2, 1.],
                    g - 0.3,
                    g + 0.6 * odd(i + 40) + 0.2,
                );
            }
            folk(s, &[(-2., 1.6), (3., 2.), (12., -1.), (-15., 6.)], g);
        }
    }
}
