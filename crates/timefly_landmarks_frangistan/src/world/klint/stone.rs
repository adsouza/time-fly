//! The hard ones.
use super::*;

/// The Giant's Causeway. It's forty thousand posts, and nobody hammered them in. A giant did it, or it was lava getting cold.
pub(super) fn causeway(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 1.2;
    s.block([112, 122, 82], [0., -34., 110., 34.], -34., y);
    // It goes out into the sea at +z, and it gets lower, like stairs for somebody with very big feet.
    let r = if s.near() { 1.05 } else { 1.9 };
    let (dx, dz) = (r * 1.732, r * 1.5);
    let rows = (62. / dz) as i32;
    for j in 0..rows {
        let z = -18. + dz * j as f32;
        let half = 15. - 9.4 * ((z + 18.) / 62.).powf(1.4);
        let cols = (half / dx) as i32;
        for i in -cols..=cols {
            let x = dx * (i as f32 + 0.5 * (j % 2) as f32);
            let k = (i + 40) as usize * 7 + j as usize * 3;
            let ridge = 6.4
                * (1. - (x / (half + 1.)).powi(2)).max(0.)
                * (1. - ((z + 2.) / 48.).powi(2)).max(0.05);
            let top = (0.4 + ridge + 0.9 * odd(k)).max(0.3);
            let c = tone(
                if top < 1.3 {
                    [54, 54, 56]
                } else {
                    [122, 112, 98]
                },
                (16. * odd(k + 5)) as i32 - 8,
            );
            s.post(c, Vec2::new(x, z), &[(r * 0.985, -8.), (r * 0.985, top)], 6);
        }
    }
    // The cliff, and the Organ, that nobody can play.
    scarp(
        s,
        [112, 96, 82],
        [0., -44., 110., 14.],
        [-34., 27.],
        s.steps(16, 11, 6),
    );
    for i in 0..s.steps(26, 18, 8) {
        let x = 26. + 24. * i as f32 / s.steps(26, 18, 8) as f32;
        let h = 9. + 3. * (PI * (x - 26.) / 24.).sin();
        s.post(
            tone(BASALT, (20. * odd(i)) as i32),
            Vec2::new(x, -36.4),
            &[(0.62, 0.), (0.62, h)],
            6,
        );
    }
    // His boot. He was running away. It's a size ninety-something.
    let b = Vec2::new(-32., -12.);
    s.block(BASALT, [b.x, b.y, 3.4, 1.7], 0., y + 0.9);
    s.block(BASALT, [b.x - 1., b.y, 1.4, 1.6], y + 0.8, y + 2.3);
    s.boulder(BASALT, b + Vec2::new(1.5, 0.), y + 0.5, 0.8);
    for i in 0..s.steps(20, 14, 6) {
        s.boulder(
            tone(BASALT, -8),
            Vec2::new(-46. + 26. * odd(i), -16. + 22. * odd(i + 30)),
            0.3,
            0.7 + 0.6 * odd(i + 60),
        );
    }
    match phase {
        "painter" => {
            // Susanna. She painted it, and everybody in London said oh, is that real.
            folk(s, &[(-26., -20.)], y);
            s.block(OAK, [-25., -20., 0.1, 1.2], y + 0.8, y + 1.7);
            for e in [-0.5, 0.5] {
                s.rod(
                    OAK,
                    Vec3::new(-24.9, y, -20. + e),
                    Vec3::new(-25., y + 1.7, -20.),
                    0.04,
                );
            }
        }
        "emperor" => {
            folk(
                s,
                &[(-28., -20.), (-27., -21.), (-29., -22.), (-24., -20.)],
                y,
            );
            s.post(
                DARK,
                Vec2::new(-28., -20.),
                &[(0.2, y + 1.7), (0.18, y + 2.1)],
                8,
            );
        }
        _ => {
            folk(
                s,
                &[
                    (-26., -20.),
                    (-24., -21.),
                    (-22., -19.),
                    (-20., -22.),
                    (-29., -13.),
                    (20., -26.),
                    (22., -27.),
                ],
                y,
            );
            folk(s, &[(1., -10.), (-2., -6.)], 8.);
        }
    }
}

/// The Dog's Head. Corsica's red, and it's got animals in it, and they've all been turned to stone. He's a good boy.
pub(super) fn dog(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [206, 112, 76];
    let y = 0.64;
    s.block([172, 132, 92], [0., 6., 76., 52.], 0., 0.62);
    let spire = |s: &mut Site, i: usize, p: Vec2, h: f32, r: f32| {
        s.post(
            tone(c, (26. * odd(i)) as i32 - 13),
            p,
            &[
                (r, 0.),
                (0.86 * r, 0.4 * h),
                (0.6 * r, 0.7 * h),
                (0.24 * r, h),
            ],
            s.steps(8, 6, 5),
        );
    };
    for i in 0..s.steps(16, 12, 7) {
        let p = Vec2::new(-34. + 4.6 * i as f32, -14. - 6. * odd(i + 3));
        spire(s, i, p, 14. + 13. * odd(i + 9), 4. + 1.4 * odd(i));
    }
    spire(s, 2, Vec2::new(21., -20.), 27.4, 5.);
    // His neck's here. Then his face, looking at +x, and there's his ear, and his nose. The wind did it.
    let p = Vec2::new(4., 2.);
    s.post(c, p, &[(5.2, 0.), (4.2, 5.), (3.2, 9.6)], s.steps(9, 7, 6));
    s.block(tone(c, 8), [p.x + 0.6, p.y, 6.4, 4.4], 9., 14.);
    s.block(tone(c, 4), [p.x + 5.4, p.y, 4.4, 3.], 9.4, 12.2);
    s.boulder(tone(c, -34), Vec2::new(p.x + 7.6, p.y), 12., 0.8);
    s.taper(
        tone(c, -8),
        [p.x - 1.6, p.y - 1.5, 2., 1.4],
        13.8,
        16.6,
        [0.5, 0.4],
    );
    s.taper(
        tone(c, -8),
        [p.x - 1.6, p.y + 1.5, 2., 1.4],
        13.8,
        16.4,
        [0.5, 0.4],
    );
    s.block(tone(c, -40), [p.x + 6., p.y, 3.4, 3.06], 10.2, 10.5);
    for e in [-1., 1.] {
        s.boulder(
            tone(c, -46),
            Vec2::new(p.x + 2.9, p.y + 2.1 * e),
            12.6,
            0.42,
        );
    }
    for i in 0..s.steps(9, 7, 4) {
        s.boulder(
            [92, 116, 72],
            Vec2::new(-30. + 7. * i as f32, 14. + 9. * odd(i)),
            0.9,
            1. + 0.6 * odd(i),
        );
    }
    s.girder(
        [206, 176, 136],
        2.,
        Vec3::new(-37., 0.8, 11.),
        Vec3::new(37., 0.8, 9.),
        [0.4, 0.4],
    );
    if phase == "goats" {
        for i in 0..6 {
            sheep(s, Vec2::new(-16. + 3.4 * i as f32, 8. + 5. * odd(i)), y);
        }
        folk(s, &[(-20., 10.)], y);
    } else {
        folk(s, &[(14., 10.), (15., 11.), (16., 10.), (-12., 9.)], y);
    }
}

/// Monte San Giorgio, at Meride. They dug it for lamp oil. There's a lizard in it with a neck like a fishing rod.
pub(super) fn meride(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    let y = 0.66;
    s.block([146, 156, 102], [0., 4., 76., 56.], 0., 0.62);
    let shale: Colour = [92, 86, 84];
    // It's in layers, all tipped up, like a dropped book.
    let n = s.steps(14, 10, 6);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let c = if i % 3 == 1 {
            shale
        } else {
            tone([196, 186, 162], (18. * odd(i)) as i32 - 9)
        };
        s.block(
            c,
            [0. - 3. * t, -17. - 2.6 * t, 66. - 18. * t, 13.],
            16. * t,
            16. * (t + 1. / n as f32) + 0.02,
        );
    }
    s.block(TURF, [-3., -20., 48., 11.], 16., 16.5);
    s.light(DARK, Vec3::new(-14., y, -10.46), Vec2::Y, [2.4, 2.6], true);
    s.block(OAK, [-15.4, -10.2, 0.3, 0.5], 0., y + 2.9);
    s.block(OAK, [-12.6, -10.2, 0.3, 0.5], 0., y + 2.9);
    s.block(OAK, [-14., -10.2, 3.4, 0.5], y + 2.7, y + 3.);
    for e in [-0.35, 0.35] {
        s.beam(
            [112, 108, 106],
            Vec3::new(-14. + e, 0.72, -10.),
            Vec3::new(-14. + e, 0.72, 10.),
            0.05,
        );
    }
    if phase == "oil" {
        s.block(shale, [-14., -2., 1.3, 1.9], y + 0.5, y + 1.4);
        s.block([206, 186, 156], [16., 2., 16., 9.], 0., 6.4);
        s.ridged(TILE, [16., 2., 16.6, 9.6], 6.4, 2.6);
        s.post(
            [172, 112, 86],
            Vec2::new(26., 0.),
            &[(1.1, 0.), (0.7, 17.)],
            10,
        );
        for k in 0..3 {
            s.boulder(
                [122, 116, 112],
                Vec2::new(26.6 + 1.2 * k as f32, 0.),
                17.4 + 2. * k as f32,
                1. + 0.5 * k as f32,
            );
        }
        folk(s, &[(-11., -4.), (-10., 1.), (8., 9.), (-16., 3.)], y);
        return;
    }
    // Tanystropheus. That's all neck, from there to there. It's only got thirteen bones in, so it couldn't do a bend.
    let slab: Colour = [142, 132, 120];
    let bone: Colour = [58, 48, 44];
    s.block(slab, [8., 6., 17., 5.4], 0., y + 0.5);
    let t = y + 0.54;
    let at = |x: f32, z: f32| Vec3::new(8. + 2.4 * x, t, 6. + 2.4 * z);
    for k in 0..13 {
        let [a, b] = [k, k + 1].map(|j| j as f32 / 13.);
        let c = |u: f32| at(-0.4 + 3. * u, 0.5 * (1.6 * u).sin());
        s.beam(bone, c(a), c(a + 0.86 * (b - a)), 0.12);
    }
    s.beam(bone, at(2.62, 0.5), at(2.95, 0.5), 0.2);
    s.beam(bone, at(-0.4, 0.), at(-1.4, -0.1), 0.24);
    s.beam(bone, at(-1.4, -0.1), at(-3.2, 0.5), 0.09);
    for i in 0..6 {
        let x = -0.5 - 0.14 * i as f32;
        s.beam(bone, at(x, -0.4), at(x, 0.36), 0.04);
    }
    for (x, e) in [(-0.45, 1.), (-0.45, -1.), (-1.4, 1.), (-1.4, -1.)] {
        s.beam(bone, at(x, 0.), at(x - 0.2, 0.6 * e), 0.07);
        s.beam(bone, at(x - 0.2, 0.6 * e), at(x + 0.12, 0.84 * e), 0.05);
    }
    if phase == "dig" {
        folk(s, &[(2., 9.4), (6., 9.6), (14., 2.6), (-8., 2.)], y);
        for i in 0..8 {
            s.block(
                slab,
                [20. + 3. * odd(i), 14. + 1.2 * i as f32 - 4., 1.4, 1.],
                0.,
                y + 0.2 + 0.4 * odd(i + 2),
            );
        }
    } else {
        s.block([196, 132, 92], [-14., 18., 22., 11.], 0., 7.4);
        for t in along(20., s.steps(20, 12, 6)) {
            s.block([152, 96, 66], [-14. + t, 12.4, 0.36, 0.3], 0., 7.6);
        }
        s.light(DARK, Vec3::new(-14., y, 12.2), Vec2::NEG_Y, [2.2, 3.], true);
        folk(s, &[(1., 10.), (3., 10.4), (9., 9.8), (16., 9.)], y);
    }
    for (i, (x, z)) in [(-34., 20.), (32., 24.), (33., -4.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + 4. * odd(i), i);
    }
}

/// Skageflå. It's a farm on a shelf. If you dropped anything it went in the fjord, and that included children.
pub(super) fn skagefla(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [122, 122, 118];
    let y = 0.7;
    scarp(s, rock, [0., -28., 78., 16.], [0., 26.], s.steps(12, 9, 5));
    s.block([122, 152, 82], [0., 0., 78., 42.], 0., y);
    let empty = phase == "now";
    // The roofs are grass. The goats used to get up there and have it.
    for (i, (x, z, l, w)) in [
        (-14., -8., 12., 7.),
        (6., -11., 9., 6.),
        (20., -5., 7., 5.),
        (-26., 2., 6., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        let log = tone([112, 82, 60], if empty { 22 } else { 0 });
        s.block(rock, [x, z, l + 0.4, w + 0.4], 0., y + 0.7);
        s.block(
            tone(log, 5 * (i % 2) as i32),
            [x, z, l, w],
            y + 0.7,
            y + 3.4,
        );
        s.ridged([112, 142, 76], [x, z, l + 1.2, w + 1.4], y + 3.4, 0.42 * w);
        s.light(
            DARK,
            Vec3::new(x - 0.2 * l, y + 0.7, z + 0.5 * w + 0.04),
            Vec2::Y,
            [1.1, 1.9],
            false,
        );
        s.square_pane(
            [182, 206, 216],
            Vec3::new(x + 0.22 * l, y + 1.6, z + 0.5 * w + 0.04),
            Vec2::Y,
            [1., 0.9],
        );
        if i == 0 && !empty {
            s.block(rock, [x, z, 1., 1.], y + 5.6, y + 7.4);
            s.boulder([206, 206, 206], Vec2::new(x + 0.4, z), y + 8.2, 0.7);
        }
    }
    // The way up. When the tax man came they pulled the ladder in, and shouted that there was nobody home.
    if !empty {
        for e in [-0.35, 0.35] {
            s.beam(
                OAK,
                Vec3::new(30. + e, y - 0.5, 21.6),
                Vec3::new(30. + e, y + 3.6, 17.),
                0.07,
            );
        }
        for k in 0..8 {
            let t = (k as f32 + 0.5) / 8.;
            s.rod(
                OAK,
                Vec3::new(29.65, y - 0.5 + 4.1 * t, 21.6 - 4.6 * t),
                Vec3::new(30.35, y - 0.5 + 4.1 * t, 21.6 - 4.6 * t),
                0.05,
            );
        }
        for i in 0..7 {
            sheep(s, Vec2::new(-20. + 6. * i as f32, 6. + 7. * odd(i)), y);
        }
        for (x, z) in [(-6., 4.), (-3., 6.)] {
            // They're on a string. It's so they can play.
            folk(s, &[(x, z)], y);
            s.beam(
                [206, 192, 162],
                Vec3::new(x, y + 0.9, z),
                Vec3::new(-9., y + 0.9, -4.4),
                0.03,
            );
        }
        folk(s, &[(8., 0.), (26., 14.)], y);
    } else {
        folk(s, &[(-4., 8.), (-3., 9.), (4., 12.), (26., 14.)], y);
        for x in along(70., s.steps(18, 12, 6)) {
            s.rod(
                [112, 116, 118],
                Vec3::new(x, y, 20.4),
                Vec3::new(x, y + 1., 20.4),
                0.04,
            );
        }
        s.beam(
            [112, 116, 118],
            Vec3::new(-35., y + 1., 20.4),
            Vec3::new(35., y + 1., 20.4),
            0.03,
        );
    }
    for i in 0..s.steps(8, 6, 3) {
        let x = -36. + 10. * i as f32;
        s.post(
            [226, 226, 218],
            Vec2::new(x, -18.4),
            &[(0.2, y), (0.12, y + 5.)],
            6,
        );
        s.boulder(
            [122, 156, 82],
            Vec2::new(x, -18.4),
            y + 5.4,
            1.7 + 0.5 * odd(i),
        );
    }
}

/// Skuleberget. It was squashed under two miles of ice, and it's still getting up.
pub(super) fn skule(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [166, 122, 106];
    if phase == "island" {
        // That's all there was. Everything else in Sweden round here was underwater, and there was a seal on it.
        s.block([146, 172, 186], [0., 0., 84., 60.], 0., 0.8);
        for i in 0..s.steps(22, 15, 8) {
            let r = 13. * odd(i).sqrt();
            let v = Vec2::from_angle(TAU * odd(i + 40));
            s.boulder(
                tone(rock, (20. * odd(i + 9)) as i32 - 10),
                r * v,
                0.8,
                6.8 - 0.32 * r,
            );
        }
        s.boulder(rock, Vec2::ZERO, 2., 7.4);
        let p = Vec2::new(15., 6.);
        s.beam(
            [92, 92, 98],
            point(p, 1.3),
            point(p + Vec2::new(1.6, 0.4), 1.7),
            0.44,
        );
        s.boulder([92, 92, 98], p + Vec2::new(1.9, 0.5), 2., 0.36);
        for (i, (x, z)) in [(-30., 20.), (28., -22.), (-26., -21.), (32., 22.)]
            .into_iter()
            .enumerate()
        {
            s.taper(
                [232, 242, 246],
                [x, z, 7. + 3. * odd(i), 6.],
                0.,
                2.6 + 1.6 * odd(i),
                [4., 3.],
            );
        }
        return;
    }
    let y = 0.66;
    s.block([112, 132, 82], [0., 14., 84., 32.], 0., 0.62);
    scarp(s, rock, [-24., -12., 36., 22.], [0., 46.], s.steps(7, 5, 3));
    scarp(
        s,
        tone(rock, -6),
        [24., -12., 36., 22.],
        [0., 43.],
        s.steps(7, 5, 3),
    );
    s.block(tone(rock, 6), [0., -18., 12.2, 12.], 0., 45.);
    // The sea used to come to here, and it sucked a hole in it. Then the hole went up in the air, with the mountain.
    s.block(tone(rock, -4), [0., -7., 12.2, 11.], 0., 13.);
    s.block(tone(rock, 4), [0., -7., 12.2, 11.], 20., 45.4);
    for e in [-1., 1.] {
        s.block(rock, [5. * e, -7., 2.4, 11.], 13., 20.);
        s.taper(rock, [3.2 * e, -7., 2., 11.], 17.6, 20., [3.6, 11.]);
    }
    s.block([62, 52, 50], [0., -11.6, 8., 0.6], 13., 20.);
    if phase == "robbers" {
        s.post(
            [238, 136, 48],
            Vec2::new(0., -5.4),
            &[(0.7, 13.), (0.4, 14.), (0., 15.)],
            7,
        );
        folk(s, &[(-2., -4.), (2., -3.6), (1.4, -7.)], 13.);
        s.block(OAK, [-2.8, -8., 1.3, 0.8], 13., 13.8);
        s.beam(
            [206, 192, 162],
            Vec3::new(1., 13.2, -1.4),
            Vec3::new(1.4, y, 0.),
            0.05,
        );
        folk(s, &[(12., 16.), (13., 17.)], y);
        s.block([112, 86, 62], [15.4, 16.6, 2.4, 1.3], y + 0.6, y + 1.3);
    } else {
        for x in [-2.6, -1.4] {
            s.rod(
                [172, 176, 180],
                Vec3::new(x, y, -1.4),
                Vec3::new(x, 13., -1.4),
                0.05,
            );
        }
        for k in 0..s.steps(24, 14, 6) {
            let h = 1. + 12. * k as f32 / s.steps(24, 14, 6) as f32;
            s.rod(
                [172, 176, 180],
                Vec3::new(-2.6, h, -1.4),
                Vec3::new(-1.4, h, -1.4),
                0.04,
            );
        }
        folk(s, &[(1., -3.), (-2., -4.)], 13.);
        // The chairs. You sit down, and it goes up, and you don't have to have done anything.
        let line = |t: f32, e: f32| Vec3::new(34. + 1.6 * e, 6. + 43. * t, 26. - 30. * t);
        for e in [-1., 1.] {
            s.rod([82, 86, 92], line(0., e), line(1., e), 0.05);
            for k in 0..4 {
                let p = line(0.12 + 0.24 * k as f32 + 0.1 * e, e);
                s.rod([82, 86, 92], p, p - Vec3::new(0., 2.2, 0.), 0.04);
                s.block([206, 62, 46], [p.x, p.z, 1.4, 0.5], p.y - 2.5, p.y - 2.2);
                s.block(
                    [206, 62, 46],
                    [p.x, p.z - 0.3, 1.4, 0.1],
                    p.y - 2.5,
                    p.y - 1.6,
                );
            }
        }
        s.post(
            [122, 126, 132],
            Vec2::new(34., 26.),
            &[(0.4, 0.), (0.3, 6.6)],
            8,
        );
        s.beam(
            [122, 126, 132],
            Vec3::new(32., 6.2, 26.),
            Vec3::new(36., 6.2, 26.),
            0.2,
        );
        s.block([142, 106, 76], [22., 24., 9., 6.], 0., 4.);
        s.ridged([92, 88, 86], [22., 24., 9.8, 6.8], 4., 1.6);
        folk(s, &[(29., 24.), (30., 25.), (10., 14.)], y);
    }
    for i in 0..s.steps(12, 9, 5) {
        let p = Vec2::new(-38. + 6. * i as f32, 14. + 13. * odd(i));
        if p.x < 16. {
            s.post(
                [72, 102, 72],
                p,
                &[
                    (0.3, 0.4),
                    (0.3, 1.6),
                    (2., 1.7),
                    (1.2, 5.),
                    (0., 9. + 3. * odd(i)),
                ],
                7,
            );
        }
    }
}

/// The Flow Country. It's a wet sponge as big as a county, and it's holding its breath, and please don't make it let go.
pub(super) fn flows(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([142, 132, 86], [0., 0., 96., 76.], 0., 0.62);
    let planted = phase == "trees";
    let n = s.steps(34, 24, 12);
    for i in 0..n {
        // Little black ponds. They've got no fish in, it's too sour. They've got a plant in that eats flies. It's a bad place for me.
        let p = Vec2::new(-44. + 88. * odd(i), -34. + 68. * odd(i + 100));
        if p.x.abs() < 7. && p.y.abs() < 7. || (p.y + 0.12 * p.x).abs() < 3. {
            continue;
        }
        if !planted || p.x < 0. {
            let r = 2. + 3. * odd(i + 50);
            s.post([48, 62, 76], p, &[(r, 0.), (r, y + 0.04)], 9);
            s.ring([162, 142, 72], p, [r, r + 0.5], 0., y + 0.1);
        } else {
            s.boulder([172, 156, 92], p, 0.6, 0.6);
        }
    }
    for i in 0..s.steps(50, 30, 10) {
        let p = Vec2::new(-45. + 90. * odd(i + 7), -35. + 70. * odd(i + 170));
        s.boulder(
            [[162, 92, 72], [156, 162, 82], [186, 162, 102]][i % 3],
            p,
            0.6,
            0.34 + 0.2 * odd(i),
        );
    }
    if planted {
        for j in 0..s.steps(9, 7, 4) {
            for i in 0..s.steps(7, 6, 4) {
                // They got their tax back, for planting trees in a pond. They'd never been. They were singers.
                let p = Vec2::new(6. + 6. * i as f32 + 0.6 * odd(i), -33. + 8. * j as f32);
                s.post(
                    [62, 96, 66],
                    p,
                    &[
                        (0.16, 0.4),
                        (0.16, y + 0.4),
                        (1.3, y + 0.5),
                        (0., y + 3.4 + odd(i + j)),
                    ],
                    6,
                );
                s.block([72, 56, 46], [p.x, p.y + 2.6, 6., 0.7], 0., y + 0.03);
            }
        }
        folk(s, &[(-2., 9.), (-3., 10.)], y);
        return;
    }
    // The tower. It's a wooden box with its corners pushed over, so you can see the ponds. There's one that looks like a jigsaw.
    s.girder(
        [172, 146, 112],
        1.5,
        Vec3::new(-47., y + 0.5, 5.6),
        Vec3::new(0., y + 0.5, 0.),
        [0.3, 0.3],
    );
    let wood: Colour = [152, 122, 92];
    let k = s.steps(10, 7, 4);
    for i in 0..k {
        let t = i as f32 / k as f32;
        let w = 5. - 1.2 * t;
        s.block(
            tone(wood, if i % 2 == 0 { 0 } else { -9 }),
            [0.8 * t, 0., w, w],
            y + 8.6 * t,
            y + 8.6 * (t + 1. / k as f32) + 0.02,
        );
    }
    s.square_pane(DARK, Vec3::new(-2.46, y, 0.), Vec2::NEG_X, [1.1, 2.2]);
    s.block(wood, [0.8, 0., 4.4, 4.4], y + 8.6, y + 8.8);
    for (a, b, l, w) in [
        (0.8, 2.1, 4.4, 0.1),
        (0.8, -2.1, 4.4, 0.1),
        (2.95, 0., 0.1, 4.4),
        (-1.35, 0., 0.1, 4.4),
    ] {
        s.block(tone(wood, 12), [a, b, l, w], y + 8.8, y + 9.9);
    }
    folk(s, &[(0.4, 0.8), (1.6, -0.6)], y + 8.8);
    folk(s, &[(-20., 2.4)], y + 0.8);
    for i in 0..3 {
        // A greenshank. It's got wellies on.
        let p = Vec2::new(12. + 5. * i as f32, 10. - 6. * i as f32);
        s.rod([142, 156, 112], point(p, y), point(p, y + 0.5), 0.03);
        s.boulder([172, 166, 156], p, y + 0.6, 0.2);
        s.rod(
            [92, 96, 92],
            point(p + Vec2::new(0.2, 0.), y + 0.75),
            point(p + Vec2::new(0.55, 0.), y + 0.72),
            0.02,
        );
    }
}
