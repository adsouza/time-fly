//! The wet ones, and the sandy ones that used to be wet.
use super::*;

/// Reeds. They're all doing the same thing.
fn reeds(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, n: usize) {
    for i in 0..n {
        let p = Vec2::new(x + l * (odd(i) - 0.5), z + w * (odd(i + n) - 0.5));
        let h = 1.8 + 0.8 * odd(i + 5);
        s.post(
            tone([172, 162, 96], (30. * odd(i)) as i32 - 15),
            p,
            &[(0.5, y), (0.62, y + 0.7 * h), (0.2, y + h)],
            5,
        );
    }
}

/// Parnidis dune, at Nida. They cut the trees down, and it turned out the trees were holding it.
pub(super) fn nida(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SAND, [0., 0., 124., 90.], 0., 0.7);
    // It's a wave, only it's sand, so it takes a hundred years to land on you.
    let high = |p: Vec2| {
        let q = p - Vec2::new(-1., -8.);
        let x = 1. - (if q.x < 0. { -q.x / 46. } else { q.x / 33. }) - 0.06 * (0.16 * q.y).sin();
        let z = 1. - q.y.abs() / 35.;
        0.6 + 24.8 * ease(0., 0.72, x.max(0.) * z.max(0.))
    };
    s.land(Vec2::new(60., 44.), [80, 60], high, |p, steep| {
        let c = tone(SAND, (10. * (0.9 * p.x + 0.3 * p.y).sin()) as i32 - 2);
        (high(p) > 0.75).then(|| mix(c, [206, 184, 138], 0.6 * steep))
    });
    s.block(SAND, [-1., -8., 22., 22.], 0.5, 18.);
    match phase {
        "buried" => {
            // That was somebody's roof. It still is. You go in down the chimney.
            for (i, (x, z)) in [(37., -16.), (40., -2.), (36., 9.)].into_iter().enumerate() {
                let up = 1.6 - 1.1 * i as f32 * 0.6;
                s.block([122, 94, 70], [x, z, 9., 6.], 0.5, 0.7 + up.max(0.4));
                s.ridged([146, 126, 92], [x, z, 10., 7.], 0.7 + up.max(0.4), 3.4);
            }
            s.block([132, 106, 80], [50., 14., 9., 6.], 0.5, 3.6);
            s.ridged([152, 132, 96], [50., 14., 10., 7.], 3.6, 3.4);
            folk(s, &[(45., 8.), (46., 9.), (47., 7.6)], 0.7);
        }
        "crows" => {
            // He's in the bush. The crow on the string's a friend of his. The other ones think it's lunch.
            for i in 0..6 {
                let v = Vec2::from_angle(TAU * i as f32 / 6.);
                s.rod(
                    [116, 132, 82],
                    point(Vec2::new(46., 14.) + 1.6 * v, 0.7),
                    point(Vec2::new(46., 14.) + 0.3 * v, 2.6),
                    0.24,
                );
            }
            s.beam(
                [206, 196, 162],
                Vec3::new(44., 1.1, 13.),
                Vec3::new(40., 0.8, 6.),
                0.03,
            );
            for i in 0..s.steps(16, 10, 5) {
                let p = Vec2::new(37. + 7. * odd(i), 1. + 6. * odd(i + 16));
                s.boulder([112, 114, 120], p, 1., 0.22);
                s.boulder([36, 36, 40], p + Vec2::new(0.24, 0.), 1.16, 0.13);
            }
            s.block([176, 166, 132], [40.5, 4., 7., 6.], 0.68, 0.76);
            boat(s, Vec2::new(52., 30.));
            folk(s, &[(48.5, 12.)], 0.7);
        }
        _ => {
            // It's a sundial. It's for telling you how long it took to get up here.
            s.block([186, 182, 176], [-1., -8., 1.4, 1.4], 25.4, 32.);
            for i in 0..7 {
                let v = 7. * Vec2::from_angle(0.4 + 0.4 * i as f32);
                s.block(
                    [186, 182, 176],
                    [-1. + v.x, -8. + v.y, 0.7, 0.7],
                    25.3,
                    26.2,
                );
            }
            folk(s, &[(2., -5.), (3.4, -5.2), (-4., -12.)], 25.5);
            boat(s, Vec2::new(52., 30.));
            for i in 0..s.steps(12, 8, 4) {
                let p = Vec2::new(-54. + 9. * odd(i), -38. + 76. * odd(i + 12));
                s.rod([166, 116, 80], point(p, 0.6), point(p, 8.), 0.24);
                s.boulder([72, 106, 66], p, 8.6, 2.2);
            }
        }
    }
}

/// A flat boat with a flag on that says where you live. It's so they can tell you off.
fn boat(s: &mut Site, p: Vec2) {
    s.block(POND, [p.x, p.y, 18., 12.], 0.5, 0.74);
    s.placed(p, 0.2, |s| {
        s.beam(
            [72, 58, 48],
            Vec3::new(-5., 1.1, 0.),
            Vec3::new(5., 1.1, 0.),
            0.9,
        );
        s.block([112, 90, 70], [0., 0., 9., 1.7], 1.5, 1.8);
        s.rod(OAK, Vec3::new(0.6, 1.6, 0.), Vec3::new(0.6, 10.8, 0.), 0.1);
        s.block([172, 122, 92], [-1.4, 0., 3.6, 0.08], 3., 8.6);
        s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
            Vec3::new(0.6, 10.8, 0.),
            1.0,
            0.8,
            0.11,
            timefly_landmarks_kit::flags::Pattern::Emblem {
                field: [36, 36, 38],
                emblem: WHITE,
                kind: timefly_landmarks_kit::flags::EmblemKind::Checkered2x2,
            },
        ));
    });
}

/// The Wadden Sea. It's a sea in the morning, and then it goes out, and you can walk to an island. You've got to be quick.
pub(super) fn wadden(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([146, 134, 116], [0., 0., 124., 84.], 0., y);
    // It doesn't go out properly. It leaves bits.
    let n = s.steps(18, 12, 6);
    let mut from = Vec3::new(-61., y + 0.05, -16.);
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let to = Vec3::new(-61. + 122. * t, y + 0.05, -16. + 9. * (6. * t).sin());
        s.girder(POND, 7., from, to, [0.3, 0.3]);
        from = to;
    }
    for i in 0..s.steps(12, 8, 4) {
        let p = Vec2::new(-52. + 104. * odd(i), 6. + 30. * odd(i + 12));
        s.post(
            [152, 166, 178],
            p,
            &[
                (1.6 + 3. * odd(i + 3), y - 0.1),
                (1.5 + 3. * odd(i + 3), y + 0.04),
            ],
            9,
        );
    }
    if phase == "flood" {
        // There was a village here. It had a church. Everybody'd got a hill to stand on, and it wasn't enough hill.
        s.post(
            [116, 128, 82],
            Vec2::new(8., 12.),
            &[(15., 0.4), (11., 3.2)],
            s.steps(14, 10, 7),
        );
        s.block([152, 92, 74], [8., 12., 9., 5.], 3.2, 6.4);
        s.ridged([172, 156, 112], [8., 12., 10., 6.4], 6.4, 4.4);
        for i in 0..6 {
            s.beam(
                [116, 92, 70],
                Vec3::new(-20. + 7. * odd(i), y + 0.1, 8. + 3. * i as f32),
                Vec3::new(-15. + 7. * odd(i), y + 0.5, 9. + 3. * i as f32),
                0.16,
            );
        }
        folk(s, &[(8., 16.), (9.2, 16.4), (4., 15.6), (12., 16.)], 3.2);
    } else {
        // They're all in a line, and the one at the front's got a stick. If the stick disappears they go round.
        for i in 0..s.steps(16, 11, 6) {
            folk(s, &[(-24. + 2. * i as f32, 10. + 0.5 * odd(i))], y - 0.12);
        }
        s.rod(
            OAK,
            Vec3::new(9., y, 10.4),
            Vec3::new(9., y + 2.6, 10.4),
            0.05,
        );
        // A box on legs. It's for if you weren't quick.
        for (x, z) in [(38., 18.), (38., 21.), (41., 18.), (41., 21.)] {
            s.rod(OAK, Vec3::new(x, 0.5, z), Vec3::new(x, 7., z), 0.16);
        }
        s.block([162, 128, 92], [39.5, 19.5, 4., 4.], 7., 7.3);
        s.block([176, 142, 104], [39.5, 19.5, 2.8, 2.8], 7.3, 9.7);
        s.ridged([112, 104, 98], [39.5, 19.5, 3.4, 3.4], 9.7, 1.1);
        s.beam(
            OAK,
            Vec3::new(37.4, 0.6, 19.5),
            Vec3::new(37.8, 7.3, 19.5),
            0.12,
        );
    }
    for i in 0..s.steps(13, 9, 4) {
        // Seals. They're sausages with a face. They've come for a lie down.
        let p = Vec2::new(-46. + 22. * odd(i), -29. - 7. * odd(i + 13));
        let v = Vec2::from_angle(3. * odd(i + 30));
        s.beam(
            tone([122, 122, 124], (30. * odd(i)) as i32 - 15),
            point(p - 0.6 * v, y + 0.3),
            point(p + 0.5 * v, y + 0.36),
            0.32,
        );
        s.boulder([132, 132, 134], p + 0.85 * v, y + 0.55, 0.22);
    }
}

/// The old lighthouse at Sulina. It's for ships. It's got a garden now.
pub(super) fn sulina(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([152, 158, 104], [0., 0., 70., 56.], 0., y);
    let n = s.steps(22, 15, 9);
    s.block([206, 200, 186], [0., 0., 8., 8.], 0.4, y + 1.2);
    s.post(WHITE, Vec2::ZERO, &[(3., y + 1.2), (2.2, y + 14.)], n);
    s.post(
        [206, 206, 202],
        Vec2::ZERO,
        &[(2.2, y + 14.), (2.9, y + 14.5), (2.9, y + 14.8)],
        n,
    );
    s.post(
        if phase == "lit" {
            [252, 226, 142]
        } else {
            [126, 142, 152]
        },
        Vec2::ZERO,
        &[(1.4, y + 14.8), (1.4, y + 17.)],
        s.steps(12, 9, 6),
    );
    s.post(
        [92, 112, 104],
        Vec2::ZERO,
        &[(1.8, y + 17.), (1.2, y + 17.9), (0.1, y + 18.8)],
        s.steps(12, 9, 6),
    );
    s.square_pane(OAK, Vec3::new(0., y + 1.2, 2.96), Vec2::Y, [1.1, 2.2]);
    for h in [6., 10.] {
        s.square_pane(
            DARK,
            Vec3::new(0., y + h, 2.72 - 0.06 * (h - 6.)),
            Vec2::Y,
            [0.6, 1.1],
        );
    }
    // The house where they kept the man.
    s.block([232, 222, 196], [-13., 0., 11., 7.], 0.4, y + 3.8);
    s.ridged([162, 92, 72], [-13., 0., 12., 8.], y + 3.8, 2.4);
    for x in [-16.4, -13., -9.6] {
        s.square_pane(DARK, Vec3::new(x, y + 1., 3.52), Vec2::Y, [0.9, 1.5]);
    }
    if phase == "lit" {
        s.block(POND, [23., 0., 24., 56.], 0.5, y + 0.04);
        for i in 0..10 {
            s.boulder(
                [146, 142, 136],
                Vec2::new(11., -25. + 5.4 * i as f32),
                y,
                0.9,
            );
        }
        s.rod(OAK, Vec3::new(-4., y, 9.), Vec3::new(-4., y + 8., 9.), 0.1);
        s.block([62, 92, 152], [-2.7, 9., 2.4, 0.06], y + 6.4, y + 8.);
        folk(s, &[(5., 6.), (6., 7.), (-6., 8.)], y);
    } else {
        reeds(s, [24., -14., 20., 22.], y - 0.1, s.steps(26, 17, 8));
        for i in 0..5 {
            tree(
                s,
                Vec2::new(15. + 4. * i as f32, 8. + 14. * odd(i)),
                6. + 3. * odd(i + 2),
                i,
            );
        }
        folk(s, &[(4., 7.), (5.2, 7.4), (6., 6.6)], y);
    }
}

/// A pelican. The front of it's a bag.
fn pelican(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let v = Vec2::from_angle(TAU * odd(i + 11));
    let q = |a: f32| p + a * v;
    s.beam(
        [236, 236, 234],
        point(q(-0.35), y + 0.5),
        point(q(0.25), y + 0.56),
        0.3,
    );
    s.beam(
        [240, 240, 238],
        point(q(0.35), y + 0.7),
        point(q(0.3), y + 1.3),
        0.08,
    );
    s.boulder([240, 240, 238], q(0.34), y + 1.38, 0.14);
    s.beam(
        [232, 142, 72],
        point(q(0.4), y + 1.34),
        point(q(0.9), y + 1.1),
        0.06,
    );
}

/// Srebarna. The islands aren't fastened on. They got up this morning and they were over there.
pub(super) fn srebarna(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block(POND, [0., 0., 104., 78.], 0., y);
    let isles = [
        (-24., -10., 13.),
        (10., -18., 11.),
        (27., 10., 12.),
        (-8., 14., 10.),
    ];
    for (i, (x, z, r)) in isles.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), odd(i), |s| {
            s.post(
                [142, 134, 86],
                Vec2::ZERO,
                &[(0.9 * r, y - 0.2), (r, y + 0.35), (0.92 * r, y + 0.5)],
                s.steps(11, 8, 6),
            );
            for k in 0..s.steps(20, 13, 7) {
                let a = TAU * odd(k + 20 * i);
                let at = r * (0.66 + 0.24 * odd(k + 7)) * Vec2::from_angle(a);
                reeds(s, [at.x, at.y, 1., 1.], y + 0.4, 1);
            }
            for k in 0..s.steps(8, 5, 3) {
                pelican(
                    s,
                    0.55 * r * odd(k + 3) * Vec2::from_angle(2.4 * k as f32),
                    y + 0.5,
                    k + i,
                );
            }
        });
    }
    if phase == "now" {
        // Somebody's made them a table. They thought it was for them, and it was.
        s.block([172, 138, 98], [6., 2., 8., 5.], y + 0.8, y + 1.);
        for (x, z) in [(2.6, 0.), (2.6, 4.), (9.4, 0.), (9.4, 4.)] {
            s.rod(OAK, Vec3::new(x, 0.3, z), Vec3::new(x, y + 0.8, z), 0.12);
        }
        for i in 0..s.steps(9, 6, 3) {
            pelican(
                s,
                Vec2::new(3.2 + 5.6 * odd(i), 0.4 + 3.4 * odd(i + 9)),
                y + 1.,
                i,
            );
        }
    }
    s.block([132, 152, 92], [0., 36., 104., 10.], 0.4, y + 0.6);
    reeds(s, [0., 29.5, 100., 3.], y - 0.1, s.steps(50, 32, 14));
    let watch: &[(f32, f32)] = if phase == "count" {
        &[(-6., 36.), (-4.6, 36.4)]
    } else {
        &[(-6., 36.), (-4.6, 36.4), (-3., 35.6), (5., 36.)]
    };
    folk(s, watch, y + 0.6);
}

/// Doñana. It's named after somebody's wife. The cat isn't.
pub(super) fn donana(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.7;
    s.block([206, 192, 142], [0., 0., 104., 76.], 0., y);
    s.block(POND, [0., -27., 104., 20.], 0.5, y + 0.04);
    // Flamingos. Pink's what they had for dinner.
    for i in 0..s.steps(26, 17, 8) {
        let p = Vec2::new(-46. + 78. * odd(i), -34. + 13. * odd(i + 26));
        let c = tone([244, 178, 172], (22. * odd(i)) as i32 - 11);
        s.rod([226, 122, 122], point(p, y), point(p, y + 0.8), 0.03);
        s.boulder(c, p, y + 1., 0.22);
        s.beam(
            c,
            point(p + Vec2::new(0.16, 0.), y + 1.05),
            point(p + Vec2::new(0.3, 0.), y + 1.6),
            0.04,
        );
    }
    // The cork oak's got birds in. It's got so many birds in, it's gone white.
    let o = Vec2::new(-18., 6.);
    s.post([116, 92, 76], o, &[(1.2, 0.3), (0.8, 3.4), (0.5, 6.)], 9);
    for i in 0..s.steps(8, 6, 4) {
        s.boulder(
            tone([102, 122, 78], (20. * odd(i)) as i32 - 10),
            o + 3.6 * Vec2::from_angle(2.4 * i as f32),
            7. + 0.4 * i as f32,
            2.4,
        );
    }
    s.boulder([104, 126, 80], o, 10.2, 2.4);
    for i in 0..s.steps(16, 10, 5) {
        s.boulder(
            [244, 244, 240],
            o + (1.6 + 4. * odd(i)) * Vec2::from_angle(2.1 * i as f32),
            10.2 + 0.8 * odd(i + 5),
            0.26,
        );
    }
    for i in 0..s.steps(20, 13, 6) {
        s.boulder(
            tone([112, 128, 82], (28. * odd(i)) as i32 - 14),
            Vec2::new(-48. + 96. * odd(i), 16. + 20. * odd(i + 20)),
            y + 0.2,
            0.7 + 0.7 * odd(i + 2),
        );
    }
    if phase == "duchess" {
        s.block([236, 230, 216], [22., 6., 20., 11.], 0.4, y + 6.4);
        s.ridged([182, 116, 86], [22., 6., 21., 12.], y + 6.4, 2.2);
        s.square_pane(OAK, Vec3::new(22., y, 11.52), Vec2::Y, [2., 3.]);
        for x in [14.6, 18.2, 25.8, 29.4] {
            s.square_pane(DARK, Vec3::new(x, y + 3.8, 11.52), Vec2::Y, [0.9, 1.4]);
        }
        folk(s, &[(20., 15.), (23., 15.6), (24., 14.8)], y);
    } else {
        // It's got pointy ears with brushes on, for dusting.
        for (x, z, up) in [(8., 5., 0.62), (12., 8., 0.36), (13.2, 7.2, 0.34)] {
            let k = up / 0.62;
            let p = Vec2::new(x, z);
            let c: Colour = [196, 152, 104];
            s.beam(
                c,
                point(p - Vec2::new(0.45 * k, 0.), y + up),
                point(p + Vec2::new(0.35 * k, 0.), y + 1.04 * up),
                0.2 * k,
            );
            s.boulder(c, p + Vec2::new(0.6 * k, 0.), y + 1.32 * up, 0.17 * k);
            for e in [-0.1, 0.1] {
                s.rod(
                    c,
                    point(p + Vec2::new(-0.4 * k, e), y),
                    point(p + Vec2::new(-0.4 * k, e), y + up),
                    0.06 * k,
                );
                s.rod(
                    c,
                    point(p + Vec2::new(0.35 * k, e), y),
                    point(p + Vec2::new(0.35 * k, e), y + up),
                    0.06 * k,
                );
                s.rod(
                    DARK,
                    point(p + Vec2::new(0.58 * k, e * k), y + 1.5 * up),
                    point(p + Vec2::new(0.56 * k, 1.2 * e * k), y + 1.86 * up),
                    0.02,
                );
            }
        }
        folk(s, &[(32., 20.), (33., 20.6)], y);
    }
    s.block(TURF, [0., -16.4, 104., 1.4], 0.5, y + 0.1);
}
