//! Domes: one for looking out of, some for lying down in, and some you get into on your hands and knees.
use super::*;

/// The observatory at Helwan. The front's at `+z`.
pub(super) fn helwan(s: &mut Site) {
    let comet = s.phase == Some("comet");
    let high = |p: Vec2| LOW + 0.3 + 0.5 * slow(p, 0.06);
    ground(s, [96., 84.], [56, 50], high, |p, _, _| {
        mix([212, 190, 146], [186, 162, 120], 0.5 + 0.7 * slow(p, 0.07))
    });
    let y = LOW + 0.8;
    let c: Colour = if comet {
        [232, 218, 186]
    } else {
        [206, 190, 160]
    };
    for (x, z, l, w) in [
        (0., 9., 34., 7.),
        (0., -9., 34., 7.),
        (-13.5, 0., 7., 11.),
        (13.5, 0., 7., 11.),
    ] {
        s.block(c, [x, z, l, w], y - 0.8, y + 8.);
        s.block(tone(c, 10), [x, z, l + 0.4, w + 0.4], y + 8., y + 8.5);
    }
    for k in 0..2 {
        for i in 0..7 {
            let at = Vec3::new(-13.5 + 4.5 * i as f32, y + 1. + 4. * k as f32, 12.52);
            let tall = if i == 3 && k == 0 { 0. } else { 1.9 };
            s.patch(
                DARK,
                at + Vec3::Y * if tall == 0. { -1. } else { 0. },
                Vec2::Y,
                [-0.6, 0.6],
                [0., if tall == 0. { 2.8 } else { tall }],
            );
        }
    }
    // That square one's for the weather, and the round one's for everything else.
    s.block(c, [13.5, 9., 6., 6.], y + 8., y + 14.);
    s.block(tone(c, 10), [13.5, 9., 6.6, 6.6], y + 14., y + 14.5);
    s.rod(
        OAK,
        Vec3::new(13.5, y + 14.4, 9.),
        Vec3::new(13.5, y + 19., 9.),
        0.09,
    );
    s.beam(
        OAK,
        Vec3::new(12.3, y + 18.6, 9.),
        Vec3::new(14.7, y + 18.6, 9.),
        0.12,
    );
    eye(s, c, Vec2::new(-12., 9.), y + 8.4, 5.5, comet);
    s.block(c, [-36., -10., 11., 11.], y - 0.8, y + 4.);
    eye(s, c, Vec2::new(-36., -10.), y + 4., 4.6, comet);
    for (i, x) in [-30., -22., 22., 30.].into_iter().enumerate() {
        bush(s, Vec2::new(x, 24.), y - 0.5, 6.5, i);
    }
    if comet {
        // He took a picture of the sky, and there was a smudge. He didn't see the smudge till afterwards.
        folk(s, &[(-29., -6.), (-28., -4.6), (2., 18.)], y - 0.4);
        camel(s, Vec2::new(9., 21.), 0.3, y - 0.5);
    } else {
        for i in 0..s.steps(22, 22, 12) {
            let a = TAU * (0.53 + 0.94 * i as f32 / 22.) + 0.2;
            let p = Vec2::from_angle(a) * Vec2::new(76., 66.);
            if p.y > 50. {
                continue;
            }
            let tall = 7. + 9. * odd(i + 4);
            s.block(
                tone([196, 176, 148], (30. * odd(i)) as i32 - 15),
                [p.x, p.y, 8., 7.],
                y - 1.,
                y + tall,
            );
            for k in 0..3 {
                s.block(
                    [252, 226, 132],
                    [p.x, p.y, 8.1, 1. + 0.5 * k as f32],
                    y + 1.6 + 1.9 * k as f32,
                    y + 2.4 + 1.9 * k as f32,
                );
            }
        }
        folk(s, &[(2., 18.), (3.2, 19.)], y - 0.4);
    }
}

/// A dome with a slit in it, and something long looking out of the slit.
fn eye(s: &mut Site, c: Colour, p: Vec2, lo: f32, r: f32, open: bool) {
    s.post(c, p, &[(r, lo - 0.4), (r, lo + 2.)], 16);
    dome(s, [214, 218, 216], p, lo + 2., [r, r]);
    if open {
        s.taper(
            DARK,
            [p.x, p.y + 0.52 * r, 0.24 * r, 0.9 * r],
            lo + 2.,
            lo + 2. + 0.96 * r,
            [0.22 * r, 0.1 * r],
        );
        let from = Vec3::new(p.x, lo + 2. + 0.4 * r, p.y + 0.3 * r);
        s.rod(
            [92, 82, 72],
            from,
            from + Vec3::new(0., 0.8 * r, 0.8 * r),
            0.09 * r,
        );
    }
}

/// El Bagawat: a whole hill of little houses that nobody's going to come out of.
pub(super) fn bagawat(s: &mut Site) {
    let new = s.phase == Some("new");
    let high = |p: Vec2| {
        LOW + 0.3 + 11. * ease(74., 6., (p * Vec2::new(0.8, 1.1)).length()) + 0.5 * slow(p, 0.08)
    };
    ground(s, [176., 140.], [92, 74], high, |p, _, _| {
        mix([222, 190, 136], [192, 156, 106], 0.5 + 0.7 * slow(p, 0.06))
    });
    let c: Colour = if new { [226, 206, 170] } else { [184, 142, 98] };
    for i in 0..110 {
        let (u, v) = ((i % 14) as f32, (i / 14) as f32);
        let p = Vec2::new(
            -60. + 9.2 * u + 3. * odd(i),
            -38. + 10.6 * v + 3.4 * odd(i + 200),
        );
        if p.y.abs() < 3. || (p / Vec2::new(72., 54.)).length() > 1. || p.length() < 11. {
            continue;
        }
        let r = 1.9 + 1. * odd(i + 300);
        let y = high(p);
        let tint = tone(c, (26. * odd(i + 400)) as i32 - 13);
        let size = [p.x, p.y, 2.3 * r, 2.3 * r];
        if !new && i % 4 == 1 {
            s.broken(tint, size, y - 0.2, 1.3 * r);
            continue;
        }
        s.block(tint, size, y - 1., y + 1.5 * r);
        let fallen = !new && i % 5 == 2;
        if !fallen {
            dome(s, tint, p, y + 1.5 * r, [1.02 * r, 0.9 * r]);
        }
        s.patch(
            DARK,
            Vec3::new(p.x, y, p.y + 1.16 * r),
            Vec2::Y,
            [-0.3 * r, 0.3 * r],
            [0., 0.95 * r],
        );
        if s.near() {
            for d in [-0.68, 0.68] {
                let at = Vec3::new(p.x + d * r, y + 0.3, p.y + 1.16 * r);
                s.patch(
                    tone(tint, -30),
                    at,
                    Vec2::Y,
                    [-0.18 * r, 0.18 * r],
                    [0., 0.8 * r],
                );
            }
        }
    }
    // The church in the middle hasn't got much on top. It never had a lot to say.
    let y = high(Vec2::ZERO);
    for i in 0..5 {
        for d in [-3.4, 3.4] {
            let tall = if new { 3.6 } else { 1.2 + 2. * odd(i + 60) };
            s.post(
                tone(c, 10),
                Vec2::new(-7. + 3.5 * i as f32, d),
                &[(0.55, y - 1.), (0.5, y + tall)],
                10,
            );
        }
    }
    if new {
        s.block(tone(c, 8), [0., 0., 18., 8.6], y + 3.6, y + 4.4);
        folk(
            s,
            &[(-20., 0.), (-22., 0.6), (-24., -0.4), (-26., 0.5)],
            high(Vec2::new(-23., 0.)),
        );
    } else {
        folk(
            s,
            &[(20., 0.), (21.4, 0.8), (10., 1.)],
            high(Vec2::new(18., 0.)),
        );
    }
}

/// Dirre Sheikh Hussein: white domes, in a white wall. The gate's at `+z`.
pub(super) fn hussein(s: &mut Site) {
    let phase = s.phase.unwrap_or("crowd");
    let pond = |p: Vec2| ((p - Vec2::new(-44., 26.)) / Vec2::new(17., 12.)).length();
    let high = |p: Vec2| LOW + 1.4 - 1.2 * ease(1.1, 0.7, pond(p)) + 0.4 * slow(p, 0.06);
    ground(s, [136., 112.], [90, 74], high, |p, _, _| {
        if pond(p) < 0.92 {
            [122, 142, 112]
        } else {
            mix([192, 142, 98], [146, 146, 86], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let y = LOW + 1.6;
    let c: Colour = [242, 240, 232];
    let tombs: &[(f32, f32, f32)] = if phase == "first" {
        &[(0., -8., 3.4)]
    } else {
        &[
            (0., -8., 3.4),
            (18., -12., 4.2),
            (-17., -14., 2.8),
            (-20., 3., 2.4),
            (22., 5., 2.6),
        ]
    };
    for &(x, z, r) in tombs {
        s.block(c, [x, z, 2.5 * r, 2.5 * r], y - 0.6, y + 1.5 * r);
        s.post(
            c,
            Vec2::new(x, z),
            &[
                (1.05 * r, y + 1.5 * r),
                (0.9 * r, y + 2.2 * r),
                (0.46 * r, y + 3. * r),
                (0.1 * r, y + 3.5 * r),
                (0., y + 3.8 * r),
            ],
            12,
        );
        // That's the door. It's for your knees. You go in like a cat and you come out like a bishop.
        s.patch(
            DARK,
            Vec3::new(x, y, z + 1.26 * r),
            Vec2::Y,
            [-0.5, 0.5],
            [0., 0.95],
        );
    }
    if phase != "first" {
        for d in [-1., 1.] {
            s.block(c, [34. * d, -6., 1.1, 40.], y - 0.6, y + 2.8);
            s.block(c, [19. * d, 14., 30., 1.1], y - 0.6, y + 2.8);
            s.block(c, [5. * d, 14., 2.4, 2.4], y - 0.6, y + 4.6);
            s.taper(c, [5. * d, 14., 2.4, 2.4], y + 4.6, y + 6., [0.3, 0.3]);
        }
        s.block(c, [0., -26., 69., 1.1], y - 0.6, y + 2.8);
        s.block(c, [0., 14., 8., 1.4], y + 3.2, y + 4.);
    }
    for (i, x) in [-13., 13.].into_iter().enumerate() {
        bush(s, Vec2::new(x, 23.), y - 0.3, 12., i);
    }
    match phase {
        "first" => folk(s, &[(2., -1.), (3.2, 0.)], y),
        "white" => folk(s, &[(0., 20.), (1.4, 21.), (-5., 26.), (-26., 27.)], y),
        _ => {
            for i in 0..s.steps(90, 60, 0) {
                let p = Vec2::new(-27. + 54. * odd(i + 2), 18. + 26. * odd(i + 102));
                if pond(p) < 1.1 {
                    continue;
                }
                folk(s, &[(p.x, p.y)], y - 0.2);
                if i % 2 == 0 {
                    // A stick with two ends at the top. It isn't for leaning on.
                    let a = Vec3::new(p.x + 0.5, y - 0.1, p.y);
                    let b = a + Vec3::Y * 1.5;
                    s.rod(OAK, a, b, 0.04);
                    s.rod(OAK, b, b + Vec3::new(0.2, 0.4, 0.), 0.04);
                    s.rod(OAK, b, b + Vec3::new(-0.2, 0.4, 0.), 0.04);
                }
            }
            for i in 0..8 {
                let p = Vec2::new(34. + 7. * (i % 4) as f32, 25. + 9. * (i / 4) as f32);
                tent(
                    s,
                    [[226, 218, 196], [92, 132, 176], [206, 122, 66]][i % 3],
                    p,
                    y - 0.3,
                );
            }
        }
    }
    wood(s, [130., 106.], 50, 6., high, |p| {
        pond(p) < 1.2 || (p / Vec2::new(66., 50.)).length() < 1.
    });
}
