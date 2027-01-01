//! The holes. They've cut the side off some of them, so you can see in without a torch.
use super::*;

/// One bison on a ceiling at `y`, `r` long, looking along `a`. He's lying on his back if you are.
fn bison(s: &mut Site, p: Vec2, y: f32, r: f32, a: f32) {
    let t = |x: f32, z: f32| p + Vec2::from_angle(a).rotate(r * Vec2::new(x, z));
    let body = [
        t(-0.5, -0.12),
        t(-0.42, -0.26),
        t(0.1, -0.34),
        t(0.34, -0.2),
        t(0.34, 0.12),
        t(0.1, 0.2),
        t(-0.42, 0.14),
    ];
    s.polygon(OCHRE, &body, y - 0.05, y + 0.02);
    s.polygon(
        [62, 44, 38],
        &[t(0.3, -0.18), t(0.52, -0.1), t(0.5, 0.12), t(0.3, 0.16)],
        y - 0.06,
        y + 0.02,
    );
    if s.near() {
        for x in [-0.4, -0.28, 0.08, 0.22] {
            s.beam(
                [62, 44, 38],
                point(t(x, 0.1), y - 0.04),
                point(t(x + 0.04, 0.4), y - 0.04),
                0.03 * r,
            );
        }
        s.beam(
            [62, 44, 38],
            point(t(0.42, -0.1), y - 0.04),
            point(t(0.52, -0.26), y - 0.04),
            0.02 * r,
        );
    }
}

/// Altamira. Everybody looked at the floor, because that's where the bones were. A girl of eight looked up.
pub(super) fn altamira(s: &mut Site) {
    let phase = s.phase.unwrap_or("shut");
    let y = 0.64;
    s.block([126, 156, 86], [0., 0., 84., 64.], 0., 0.62);
    // The big room, with this side cut off. The roof's so low that they painted it sitting down.
    let (l, w) = (18., 10.);
    s.block([186, 170, 142], [0., 1., l, w], 0., y);
    cliff(s, LIME, [0., -9., 34., 10.], [0., 5.4], s.steps(9, 6, 4));
    for e in [-1., 1.] {
        cliff(s, LIME, [13. * e, 1., 8., 10.], [0., 5.], s.steps(4, 3, 2));
    }
    let top = 3.1;
    s.block([222, 206, 172], [0., 1., l + 0.4, w], top, top + 1.2);
    s.block([116, 146, 78], [0., -3., 36., 20.], 5.4, 6.2);
    s.block([116, 146, 78], [0., 1., l + 0.4, w], top + 1.2, 6.2);
    let n = s.steps(17, 12, 6);
    for i in 0..n {
        let p = Vec2::new(
            -7.4 + 2.9 * (i % 6) as f32 + odd(i),
            -2.2 + 2.9 * (i / 6) as f32 + 0.8 * odd(i + 9),
        );
        bison(
            s,
            p,
            top,
            1.9 + 0.7 * odd(i + 30),
            0.7 * odd(i + 12) - 0.3 + PI * (i % 2) as f32,
        );
    }
    match phase {
        "painters" => {
            folk(s, &[(-3., 2.), (1., 3.), (4., 1.4), (7., 9.), (9., 10.)], y);
            fire(s, Vec2::new(3., 11.), y);
            for (x, z) in [(-3.6, 2.6), (1.7, 3.6)] {
                // The lamp's a stone with a bit of bone in it. It burns clean, so there wasn't any soot, so nobody believed them.
                s.post(
                    [146, 136, 122],
                    Vec2::new(x, z),
                    &[(0.2, y), (0.24, y + 0.12)],
                    7,
                );
                s.post(
                    [248, 186, 82],
                    Vec2::new(x, z),
                    &[(0.08, y + 0.12), (0., y + 0.4)],
                    5,
                );
            }
        }
        "girl" => {
            folk(s, &[(-4., 0.)], y);
            // This is María. The other one's her dad, and he's looking at the floor.
            s.post(
                [232, 226, 216],
                Vec2::new(1., 2.),
                &[
                    (0.36, y),
                    (0.16, y + 0.7),
                    (0.16, y + 0.85),
                    (0.14, y + 1.15),
                    (0., y + 1.25),
                ],
                9,
            );
            s.rod(
                DARK,
                Vec3::new(1.3, y + 0.3, 2.),
                Vec3::new(1.3, y + 0.9, 2.),
                0.03,
            );
            s.boulder([248, 206, 102], Vec2::new(1.3, 2.), y + 0.9, 0.12);
            for i in 0..5 {
                s.boulder(
                    [166, 146, 116],
                    Vec2::new(-6. + 0.9 * i as f32, -1.4),
                    y,
                    0.24 + 0.2 * odd(i),
                );
            }
        }
        _ => {
            for x in along(l, s.steps(24, 14, 6)) {
                s.rod(
                    [92, 98, 104],
                    Vec3::new(x, y, 6.6),
                    Vec3::new(x, y + 2., 6.6),
                    0.04,
                );
            }
            s.beam(
                [92, 98, 104],
                Vec3::new(-9., y + 2., 6.6),
                Vec3::new(9., y + 2., 6.6),
                0.05,
            );
            folk(s, &[(-2., 9.), (0., 9.6), (2.4, 9.), (5., 11.)], y);
            s.block([206, 202, 192], [28., 14., 16., 9.], 0., 4.6);
            s.block([142, 162, 172], [28., 18.52, 13., 0.1], 1.2, 3.8);
        }
    }
    for (i, (x, z)) in [(-34., 20.), (-30., -24.), (32., -22.), (-22., 26.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 7. + 3. * odd(i), i);
    }
}

/// Atapuerca. They wanted a railway. They cut straight through a hill, and it was full of people.
pub(super) fn atapuerca(s: &mut Site) {
    let phase = s.phase.unwrap_or("dig");
    let y = 0.66;
    let long = 84.;
    s.block([196, 180, 148], [0., 0., long, 12.], 0., 0.62);
    let n = s.steps(14, 9, 5);
    for e in [-1., 1.] {
        let tall = if e < 0. { 17. } else { 12. };
        cliff(s, LIME, [0., 15. * e, long, 18.], [0., tall], n);
        for i in 0..s.steps(12, 8, 4) {
            s.boulder(
                [112, 132, 82],
                Vec2::new(-39. + 7. * i as f32, (17. + 5. * odd(i)) * e),
                0.94 * tall,
                1.3 + 0.8 * odd(i + 4),
            );
        }
    }
    // Three caves, filled up to the brim with red mud. You read it from the bottom.
    for (k, (x, w)) in [(-26., 11.), (2., 9.), (27., 13.)].into_iter().enumerate() {
        for i in 0..11 {
            let [lo, hi] = [i, i + 1].map(|j| 0.6 + 13.2 * j as f32 / 11.);
            let c = tone(
                [184, 112, 72],
                [0, 16, -14, 24, -6, 10, -20, 18, -2, 12, -10][(i + k) % 11],
            );
            s.block(c, [x, -6.2, w - 0.35 * i as f32, 1.4], lo, hi);
        }
    }
    if phase == "train" {
        for e in [-0.5, 0.5] {
            s.beam(
                [122, 116, 112],
                Vec3::new(-0.5 * long, y + 0.16, e),
                Vec3::new(0.5 * long, y + 0.16, e),
                0.05,
            );
        }
        for x in along(long, s.steps(70, 36, 12)) {
            s.block([112, 86, 66], [x, 0., 0.3, 2.], 0., y + 0.1);
        }
        let c: Colour = [52, 62, 56];
        s.beam(
            c,
            Vec3::new(4., y + 1.6, 0.),
            Vec3::new(8.4, y + 1.6, 0.),
            0.7,
        );
        s.block(c, [3.2, 0., 1.8, 1.9], y + 0.5, y + 3.);
        s.post(
            c,
            Vec2::new(7.8, 0.),
            &[(0.22, y + 2.2), (0.32, y + 3.4)],
            8,
        );
        for x in [3., 4.6, 6.2, 7.8] {
            for e in [-0.62, 0.62] {
                s.beam(
                    [142, 52, 42],
                    Vec3::new(x, y + 0.6, e - 0.06),
                    Vec3::new(x, y + 0.6, e + 0.06),
                    0.45,
                );
            }
        }
        for k in 0..4 {
            let x = -1.2 - 4.4 * k as f32;
            s.block([112, 92, 76], [x, 0., 3.6, 1.9], y + 0.6, y + 1.7);
            for j in 0..s.steps(4, 3, 1) {
                s.boulder(
                    [48, 46, 48],
                    Vec2::new(x - 1.2 + 0.8 * j as f32, 0.),
                    y + 1.6,
                    0.5,
                );
            }
        }
        for k in 0..3 {
            s.boulder(
                [232, 230, 226],
                Vec2::new(7. - 2.6 * k as f32, 0.3),
                y + 4.2 + 1.3 * k as f32,
                0.7 + 0.4 * k as f32,
            );
        }
        return;
    }
    for (x, w) in [(-26., 13.), (27., 15.)] {
        // Scaffolding, with a roof, so the past doesn't get rained on.
        for i in 0..4 {
            let px = x - 0.5 * w + w * i as f32 / 3.;
            for z in [-5., -2.6] {
                s.rod(
                    [172, 176, 180],
                    Vec3::new(px, y, z),
                    Vec3::new(px, 18.4, z),
                    0.07,
                );
            }
        }
        for k in 0..5 {
            s.block(
                [186, 156, 112],
                [x, -3.8, w, 2.3],
                3.4 + 3. * k as f32,
                3.5 + 3. * k as f32,
            );
            folk(s, &[(x - 3. + 1.4 * k as f32, -3.9)], 3.5 + 3. * k as f32);
        }
        s.block([222, 226, 226], [x, -8., w + 3., 13.], 18.4, 18.7);
    }
    folk(
        s,
        &[(-10., 1.), (-9., 2.), (-8., 0.4), (-7., 1.7), (10., 1.)],
        y,
    );
    // They've all got to wear a hat, in case.
    for (x, z) in [(-10., 1.), (-9., 2.), (-8., 0.4), (-7., 1.7), (10., 1.)] {
        s.boulder([246, 206, 62], Vec2::new(x, z), y + 1.75, 0.17);
    }
}

/// The dancers of El Cogul. There's lots of ladies in skirts and one very small man with nothing on.
pub(super) fn cogul(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([186, 172, 126], [0., 0., 46., 34.], 0., 0.62);
    let sand: Colour = [214, 178, 128];
    cliff(s, sand, [0., -9., 30., 9.], [0., 5.8], s.steps(9, 6, 4));
    // It's a wall that leans over you. The picture's under the leaning.
    s.block(tone(sand, 8), [0., -4.3, 14., 0.7], 0., 4.2);
    s.block(tone(sand, -8), [0., -3.4, 17., 4.4], 4.2, 6.);
    let z = -3.93;
    let red: Colour = [150, 52, 40];
    let ink: Colour = [58, 44, 42];
    for i in 0..9 {
        let x = -3.6 + 0.8 * i as f32 + if i > 4 { 0.8 } else { 0. };
        let c = if i % 3 == 1 { ink } else { red };
        let h = y + 1.1 + 0.16 * odd(i);
        s.block(c, [x, z, 0.16, 0.05], h + 0.5, h + 1.);
        s.block(c, [x, z, 0.36, 0.05], h, h + 0.52);
        s.block(c, [x, z, 0.18, 0.05], h + 1.04, h + 1.24);
        if s.near() {
            for e in [-0.1, 0.1] {
                s.block(c, [x + e, z, 0.06, 0.04], h - 0.26, h);
            }
        }
    }
    // Him.
    s.block(ink, [0.4, z, 0.13, 0.05], y + 1.3, y + 1.8);
    s.block(ink, [0.4, z, 0.13, 0.05], y + 1.84, y + 2.);
    for (x, h) in [(-5.4, 0.9), (-5., 2.4), (4.6, 2.3), (5.4, 1.2)] {
        s.block(red, [x, z, 0.8, 0.05], y + h, y + h + 0.34);
        s.block(red, [x + 0.46, z, 0.22, 0.05], y + h + 0.26, y + h + 0.5);
        for e in [-0.3, 0.3] {
            s.block(red, [x + e, z, 0.06, 0.05], y + h - 0.3, y + h);
        }
    }
    match phase {
        "painting" => {
            folk(
                s,
                &[
                    (1.4, -2.8),
                    (-3., 2.),
                    (-2., 3.4),
                    (0., 4.2),
                    (2., 3.4),
                    (3., 2.),
                ],
                y,
            );
            fire(s, Vec2::new(0., 2.), y);
        }
        "roman" => {
            folk(s, &[(2.4, -2.8), (4., 1.)], y);
            for k in 0..9 {
                s.block(
                    [232, 220, 192],
                    [2.2 + 0.17 * k as f32, z, 0.05 + 0.05 * odd(k), 0.05],
                    y + 2.6,
                    y + 2.8,
                );
            }
            s.block(LIME, [5.6, -1., 0.9, 0.9], 0., y + 1.);
        }
        _ => {
            for x in along(16., s.steps(12, 8, 4)) {
                s.rod(
                    [112, 116, 118],
                    Vec3::new(x, y, -0.6),
                    Vec3::new(x, y + 1.1, -0.6),
                    0.04,
                );
            }
            s.beam(
                [112, 116, 118],
                Vec3::new(-8., y + 1.1, -0.6),
                Vec3::new(8., y + 1.1, -0.6),
                0.05,
            );
            folk(s, &[(-2., 0.6), (-0.6, 1.), (1., 0.7), (3., 2.)], y);
            s.block([232, 226, 212], [16., 9., 10., 6.], 0., 4.);
        }
    }
    for (i, (x, z)) in [(-19., 11.), (-20., -2.), (20., -12.), (-12., 14.)]
        .into_iter()
        .enumerate()
    {
        s.post(
            [126, 112, 92],
            Vec2::new(x, z),
            &[(0.5, 0.4), (0.3, 1.9)],
            7,
        );
        s.boulder([132, 146, 108], Vec2::new(x, z), 2.9, 1.8 + 0.5 * odd(i));
    }
}

/// Risco Caído. A hole in the roof, and the sun comes in and reads the wall.
pub(super) fn caido(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    let tuff: Colour = [196, 146, 106];
    s.block([176, 150, 112], [0., 4., 62., 30.], 0., 0.62);
    cliff(s, tuff, [-20., -14., 22., 16.], [0., 15.], s.steps(7, 5, 3));
    cliff(
        s,
        tone(tuff, -8),
        [20., -14., 22., 16.],
        [0., 14.],
        s.steps(7, 5, 3),
    );
    s.block(tone(tuff, 6), [0., -17., 18.4, 10.], 0., 15.2);
    // This one's cut in half. It's as round as an egg inside, and they did it with stones.
    let p = Vec2::new(0., -11.6);
    let n = s.steps(14, 10, 6);
    let rows = s.steps(9, 6, 4);
    for k in 0..rows {
        let [a, b] = [k, k + 1].map(|j| j as f32 / rows as f32);
        let r = 3.6 * (1. - a * a).max(0.03).sqrt();
        let [lo, hi] = [a, b].map(|t| y + 5.2 * t);
        for i in 0..n {
            let [u, v] = [i, i + 1].map(|j| PI + PI * j as f32 / n as f32);
            let [q, w] = [u, v].map(Vec2::from_angle);
            s.polygon(
                tone([222, 176, 132], (k % 2) as i32 * 6),
                &[p + r * q, p + r * w, p + 9.4 * w, p + 9.4 * q],
                lo,
                hi,
            );
        }
    }
    s.block(tone(tuff, 4), [0., -14., 18.4, 5.4], y + 5.2, 15.);
    s.block([206, 166, 122], [0., -11.8, 9., 6.], 0., y);
    for i in 0..s.steps(16, 10, 5) {
        // They're all triangles. There's a reason, and I'm not saying it.
        let a = PI * (1.2 + 0.6 * odd(i));
        let q = p + 3.5 * Vec2::from_angle(a);
        s.boulder([146, 96, 66], q, y + 0.6 + 1.4 * odd(i + 21), 0.16);
    }
    let gold: Colour = [250, 226, 142];
    if phase == "light" {
        s.beam(
            gold,
            Vec3::new(2., y + 5., -10.4),
            Vec3::new(-1.6, y + 1.4, -14.6),
            0.2,
        );
        folk(
            s,
            &[
                (1., -11.),
                (2., -10.),
                (-6., 1.),
                (-4., 3.),
                (5., 2.),
                (7., 4.),
            ],
            y,
        );
    }
    for (x, h) in [
        (-26., 1.),
        (-20., 1.4),
        (-14., 1.),
        (14., 1.2),
        (21., 1.),
        (27., 5.),
        (-23., 6.),
    ] {
        s.light(
            DARK,
            Vec3::new(x, y + h - 1., -5.7),
            Vec2::Y,
            [2., 2.4],
            true,
        );
    }
    match phase {
        "light" => fire(s, Vec2::new(-5., 6.), y),
        "goats" => {
            for i in 0..s.steps(9, 7, 4) {
                let g = Vec2::new(-12. + 3. * i as f32, 3. + 4. * odd(i));
                let c: Colour = [[92, 66, 52], [222, 212, 196], [52, 46, 46]][i % 3];
                s.block(c, [g.x, g.y, 0.9, 0.34], y + 0.4, y + 0.8);
                s.block(c, [g.x + 0.55, g.y, 0.26, 0.2], y + 0.75, y + 1.05);
                for (a, b) in [(-0.35, -0.1), (-0.35, 0.1), (0.35, -0.1), (0.35, 0.1)] {
                    s.rod(
                        c,
                        Vec3::new(g.x + a, y, g.y + b),
                        Vec3::new(g.x + a, y + 0.45, g.y + b),
                        0.04,
                    );
                }
            }
            folk(s, &[(14., 5.)], y);
        }
        _ => {
            folk(s, &[(-3., 0.), (-2., 1.), (3., 0.4), (4., 2.)], y);
            s.block([142, 112, 82], [9., 0., 0.1, 1.6], y + 0.8, y + 1.7);
            s.rod(OAK, Vec3::new(9., y, 0.), Vec3::new(9., y + 0.9, 0.), 0.06);
        }
    }
    for i in 0..5 {
        s.boulder(
            [112, 142, 86],
            Vec2::new(-24. + 11. * i as f32, 14. + 3. * odd(i)),
            0.7,
            0.9 + 0.5 * odd(i + 2),
        );
    }
}

/// Gorham's Cave. The last of the Neanderthals had it. It was three miles to the beach, and then it wasn't.
pub(super) fn gorham(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let dry = phase == "last";
    let rock: Colour = [196, 190, 178];
    let y = 1.4;
    s.block([206, 192, 158], [0., 16., 96., 24.], -34., y);
    if dry {
        s.block([172, 170, 118], [0., 34., 96., 30.], -34., y - 0.1);
        for i in 0..s.steps(12, 9, 5) {
            // It was like a park. There were pine trees, and rabbits, and it went all the way to where the sea's gone.
            let p = Vec2::new(-44. + 8. * i as f32, 24. + 22. * odd(i));
            s.post([126, 96, 72], p, &[(0.3, y - 0.2), (0.2, y + 3.4)], 6);
            s.boulder([86, 116, 72], p, y + 4.4, 1.9 + 0.5 * odd(i + 5));
        }
    }
    cliff(
        s,
        rock,
        [-34., -14., 40., 40.],
        [-34., 58.],
        s.steps(8, 6, 4),
    );
    cliff(
        s,
        rock,
        [34., -14., 40., 40.],
        [-34., 54.],
        s.steps(8, 6, 4),
    );
    // The front door's as tall as a church. It goes in a hundred yards, and it gets thinner, like a sock.
    for k in 0..s.steps(8, 6, 4) {
        let n = s.steps(8, 6, 4) as f32;
        let [a, b] = [k as f32, k as f32 + 1.].map(|j| 34. * (j / n) / 1.);
        let half = |h: f32| 14.2 * (1. - 0.9 * (h / 34.).powi(2)).max(0.02);
        let w = 0.5 * (half(a) + half(b));
        for e in [-1., 1.] {
            s.block(
                tone(rock, -6 + 4 * (k % 3) as i32),
                [0.5 * (w + 14.6) * e, -10., 14.6 - w, 32.],
                y + a - 0.02,
                y + b,
            );
        }
    }
    s.block(tone(rock, 5), [0., -12., 29.4, 36.], y + 34., 60.);
    s.block([92, 80, 72], [0., -29., 29.4, 6.], -34., y + 34.);
    for k in 0..4 {
        s.block(
            tone([186, 166, 128], -8 * k),
            [0., -6. - 5. * k as f32, 28.4, 22. - 4. * k as f32],
            -34.,
            y + 0.7 * k as f32,
        );
    }
    match phase {
        "last" => {
            fire(s, Vec2::new(3., 6.), y);
            folk(
                s,
                &[(1., 7.), (4.6, 7.), (5., 5.), (-3., 9.), (-10., 22.)],
                y,
            );
            for i in 0..6 {
                s.boulder(
                    [72, 72, 96],
                    Vec2::new(6.4 + 0.4 * odd(i), 8. + 0.4 * odd(i + 3)),
                    y,
                    0.13,
                );
            }
        }
        "captain" => {
            folk(s, &[(-6., 1.)], y);
            // He wrote his name on the wall, with a candle. He's allowed, he's a captain.
            s.block([44, 40, 40], [-8., -25.94, 3.4, 0.1], y + 4., y + 4.5);
            s.block([44, 40, 40], [-8.4, -25.94, 2., 0.1], y + 3.2, y + 3.6);
            s.block([122, 86, 62], [-14., 24., 4.6, 1.5], y - 0.2, y + 0.6);
        }
        _ => {
            for i in 0..4 {
                for z in [-4., 0.] {
                    s.rod(
                        [172, 176, 180],
                        Vec3::new(-6. + 4. * i as f32, y, z),
                        Vec3::new(-6. + 4. * i as f32, y + 5., z),
                        0.07,
                    );
                }
            }
            s.block([186, 156, 112], [0., -2., 12.6, 4.4], y + 3., y + 3.1);
            folk(s, &[(-3., -2.), (2., -1.6)], y + 3.1);
            folk(s, &[(6., 6.), (8., 7.)], y);
        }
    }
    if s.near() {
        for i in 0..24 {
            // Crag martins. Twelve thousand of them come for the winter and they all want the inside.
            let p = Vec3::new(
                -16. + 32. * odd(i),
                y + 12. + 20. * odd(i + 40),
                9. + 9. * odd(i + 80),
            );
            s.rod([84, 76, 72], p, p + Vec3::new(0.34, 0.1, 0.), 0.05);
            s.rod([84, 76, 72], p, p + Vec3::new(-0.34, 0.1, 0.), 0.05);
        }
    }
}
