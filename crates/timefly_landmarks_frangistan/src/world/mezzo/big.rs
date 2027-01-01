//! The big ones.
use super::*;

/// Caserta: the king wanted one like in France, but more. Then he got a job in Spain and never slept in it.
pub(super) fn caserta(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [214, 172, 128];
    let (l, w, hi) = (247., 190., 36.);
    s.block([196, 180, 146], [0., 40., 300., 320.], 0., 0.62);
    let part = phase == "building";
    let d = 24.;
    let wings: [([f32; 4], f32); 6] = [
        ([0., 0.5 * (w - d), l, d], 1.),
        ([0.5 * (l - d), 0., d, w], 0.72),
        ([-0.5 * (l - d), 0., d, w], 0.4),
        ([0., -0.5 * (w - d), l, d], 0.24),
        ([0., 0., d, w - 2.], 0.6),
        ([0., 0., l - 2., d], 0.3),
    ];
    for (plan, done) in wings {
        let top = if part { hi * done } else { hi };
        s.block(c, plan, 0., top);
        s.block(
            tone(c, 14),
            [plan[0], plan[1], plan[2] + 0.8, plan[3] + 0.8],
            0.,
            11.4_f32.min(top),
        );
        for y in [2., 7.4, 14.4, 23., 30.4] {
            if y + 5. < top {
                glaze(
                    s,
                    Some(WHITE),
                    [
                        plan[0],
                        plan[1],
                        plan[2] + 0.8 * f32::from(y < 11.),
                        plan[3] + 0.8 * f32::from(y < 11.),
                    ],
                    &[y],
                    [1.9, if y < 14. { 2.9 } else { 4.2 }, 6.8],
                );
            }
        }
        if part {
            for t in along(plan[2].max(plan[3]) - 6., s.steps(16, 9, 4)) {
                let p = Vec2::new(plan[0], plan[1])
                    + if plan[2] > plan[3] {
                        Vec2::new(t, 0.5 * plan[3] + 1.4)
                    } else {
                        Vec2::new(0.5 * plan[2] + 1.4, t)
                    };
                s.rod(OAK, point(p, 0.4), point(p, top + 3.), 0.16);
            }
        } else {
            s.block(
                WHITE,
                [plan[0], plan[1], plan[2] + 1.4, plan[3] + 1.4],
                hi,
                hi + 1.2,
            );
            s.placed(
                Vec2::new(plan[0], plan[1]),
                if plan[2] > plan[3] { 0. } else { 0.5 * PI },
                |s| {
                    s.ridged(
                        TILE,
                        [0., 0., plan[2].max(plan[3]) - 1., d - 1.],
                        hi + 1.2,
                        4.,
                    );
                },
            );
        }
    }
    if !part {
        // The corners stick out, and the middle's got a hat with a king's place in it. There isn't a king in it.
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                s.block(
                    tone(c, 6),
                    [x * 0.5 * (l - 30.), z * 0.5 * (w - 22.), 33., 25.],
                    0.,
                    hi + 5.,
                );
                glaze(
                    s,
                    Some(WHITE),
                    [x * 0.5 * (l - 30.), z * 0.5 * (w - 22.), 33., 25.],
                    &[14.4, 23., 30.4],
                    [2., 4.2, 6.4],
                );
            }
        }
        for z in [-1., 1.] {
            let y = z * 0.5 * w;
            s.block(WHITE, [0., y, 30., 3.], 11.4, hi + 2.);
            for t in along(30., 4) {
                s.post(
                    tone(c, 20),
                    Vec2::new(t, y + 1.9 * z),
                    &[(1.1, 11.4), (1., 32.), (1.4, 33.)],
                    s.steps(10, 8, 5),
                );
            }
            s.light(
                DARK,
                Vec3::new(0., 0.7, y + 1.55 * z),
                Vec2::Y * z,
                [6.4, 9.6],
                true,
            );
            s.light(
                DARK,
                Vec3::new(0., 15., y + 1.55 * z),
                Vec2::Y * z,
                [6., 13.],
                true,
            );
            s.placed(Vec2::new(0., y), 0.5 * PI, |s| {
                s.gabled(WHITE, [0., 0., 4.4, 31.], [hi + 2., hi + 8.])
            });
        }
    }
    // The water. It's three kilometres of it, going up a hill, and this is only the bottom bit.
    if !part {
        for (k, z) in [-122., -140., -158., -176.].into_iter().enumerate() {
            let y = 0.7 + 0.8 * k as f32;
            s.block(TURF, [0., z, 150., 18.4], 0., y);
            s.block(WHITE, [0., z, 19., 18.4], 0., y + 0.3);
            s.block(POND, [0., z, 16., 18.], 0., y + 0.36);
            s.block([204, 222, 226], [0., z + 8.9, 14., 0.5], y - 0.6, y + 0.5);
        }
        for i in 0..s.steps(28, 18, 8) {
            let e = if i % 2 == 0 { 1. } else { -1. };
            tree(
                s,
                Vec2::new(e * (26. + 7. * (i % 5) as f32), -116. - 66. * odd(i)),
                12. + 5. * odd(i + 3),
                i,
            );
        }
    }
    let y = 0.65;
    match phase {
        "surrender" => {
            // Some tents, and some lorries. Two men with a pen went in. When they came out the war had stopped, here.
            for i in 0..12 {
                let p = Vec2::new(
                    -90. + 16. * (i % 6) as f32 + if i % 6 > 2 { 100. } else { 0. },
                    126. + 14. * (i / 6) as f32,
                );
                s.block([122, 122, 86], [p.x, p.y, 8., 6.], 0., y + 1.2);
                s.ridged([132, 132, 94], [p.x, p.y, 8.6, 6.8], y + 1.2, 2.2);
            }
            folk(
                s,
                &[
                    (-4., 104.),
                    (-3., 105.),
                    (3., 104.),
                    (5., 108.),
                    (6., 109.),
                    (-10., 112.),
                    (-60., 118.),
                    (40., 119.),
                ],
                y,
            );
        }
        "building" => {
            let crowd: Vec<_> = (0..16)
                .map(|i| (-80. + 160. * odd(i), 104. + 24. * odd(i + 20)))
                .collect();
            folk(s, &crowd, y);
            // There were some camels. There were elephants too, for a bit. They did stones.
            for x in [30., 38.] {
                let k: Colour = [176, 142, 96];
                s.boulder(k, Vec2::new(x, 122.), y + 1.7, 0.8);
                s.boulder(k, Vec2::new(x - 0.4, 122.), y + 2.5, 0.4);
                for (a, b) in [(-0.6, -0.3), (0.6, -0.3), (-0.6, 0.3), (0.6, 0.3)] {
                    s.beam(
                        k,
                        Vec3::new(x + a, y + 1.5, 122. + b),
                        Vec3::new(x + a, y - 0.1, 122. + b),
                        0.1,
                    );
                }
                s.beam(
                    k,
                    Vec3::new(x + 0.7, y + 1.8, 122.),
                    Vec3::new(x + 1.5, y + 2.7, 122.),
                    0.16,
                );
                s.boulder(k, Vec2::new(x + 1.7, 122.), y + 2.7, 0.26);
            }
        }
        _ => folk(
            s,
            &[
                (-6., 108.),
                (-4., 110.),
                (8., 116.),
                (20., 130.),
                (21., 131.),
                (-40., 124.),
                (2., -108.),
                (4., -110.),
            ],
            y,
        ),
    }
}

/// Noto. The whole town fell down, so they built it again, in cake. Then one night the cathedral sat down by itself.
pub(super) fn noto(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let (y, up) = (0.64, 7.);
    s.block([206, 186, 150], [0., 12., 86., 96.], 0., y);
    s.block(BISCUIT, [0., -14., 62., 54.], 0., up);
    climb(s, WHITE, 0., 46., [36., 13.], [y, up], s.steps(24, 12, 5));
    let fallen = phase == "fallen";
    let hi = 23.;
    // The front's all there. If you were standing outside you'd think, well, that's fine.
    let front = 9.;
    s.block(BISCUIT, [0., front, 24., 3.], up, hi + 9.);
    s.block(BISCUIT, [0., front, 40., 2.4], up, hi - 1.);
    for y in [hi - 7., hi - 1., hi + 8.] {
        s.block(
            tone(BISCUIT, 14),
            [0., front + 0.3, if y > hi { 25. } else { 41. }, 3.6],
            y,
            y + 0.9,
        );
    }
    for x in [-11., -6.8, -3.4, 3.4, 6.8, 11.] {
        s.post(
            tone(BISCUIT, 16),
            Vec2::new(x, front + 2.),
            &[(0.7, up), (0.6, hi - 7.4), (0.9, hi - 7.)],
            9,
        );
        if x.abs() < 8. {
            s.post(
                tone(BISCUIT, 16),
                Vec2::new(x, front + 1.8),
                &[(0.6, hi - 1.), (0.5, hi + 7.6), (0.8, hi + 8.)],
                9,
            );
        }
    }
    for (x, w, h) in [(0., 3., 6.6), (-9., 2., 4.8), (9., 2., 4.8)] {
        s.light(
            [92, 122, 102],
            Vec3::new(x, up, front + 1.52),
            Vec2::Y,
            [w, h],
            true,
        );
    }
    s.light(
        DARK,
        Vec3::new(0., hi - 0.1, front + 1.52),
        Vec2::Y,
        [2.8, 5.8],
        true,
    );
    for (i, x) in [-17., 17.].into_iter().enumerate() {
        s.block(BISCUIT, [x, front - 1., 7.4, 7.4], up, hi + 7.);
        for v in SIDES {
            s.light(
                if i == 1 { WHITE } else { DARK },
                point(Vec2::new(x, front - 1.) + 3.72 * v, hi + 1.),
                v,
                [2.2, 4.2],
                true,
            );
        }
        s.block(
            tone(BISCUIT, 14),
            [x, front - 1., 8.2, 8.2],
            hi + 6.6,
            hi + 7.4,
        );
        s.post(
            BISCUIT,
            Vec2::new(x, front - 1.),
            &[(3.2, hi + 7.4), (2.6, hi + 9.4), (0., hi + 11.6)],
            8,
        );
    }
    // Behind it is where the church is. Or isn't.
    let back = [0., -14., 36., 43.];
    if fallen {
        for (a, b) in [((-17.6, 7.), (-17.6, -35.)), ((-17.6, -35.), (17.6, -35.))] {
            s.walling(BISCUIT, [a.into(), b.into()], 1.2, [up, hi - 5.]);
        }
        for z in [-30., -22., 2.] {
            s.block(
                BISCUIT,
                [17.6, z, 1.2, 7.],
                up,
                hi - 9. + 4. * odd(z.abs() as usize),
            );
        }
        for z in [-24., -15., -6., 3.] {
            s.block(tone(BISCUIT, 12), [-7., z, 2.4, 2.4], up, hi - 4.);
        }
        // One leg gave way. It held up the next one, that held up the round bit, that everybody'd always looked up at.
        for i in 0..s.steps(110, 60, 20) {
            let p = Vec2::new(-5. + 21. * odd(i), -33. + 38. * odd(i + 200));
            s.boulder(
                tone(BISCUIT, (44. * odd(i + 7)) as i32 - 36),
                p,
                up + 0.4 + 2.4 * odd(i + 90) * (1. - (p.y + 18.).abs() / 26.).max(0.1),
                0.5 + 1.2 * odd(i + 31),
            );
        }
        for i in 0..6 {
            let p = Vec2::new(-3. + 3. * i as f32, -26. + 25. * odd(i));
            s.beam(
                OAK,
                point(p, up + 1.),
                point(p + Vec2::from_angle(i as f32) * 5., up + 4.),
                0.2,
            );
        }
        folk(
            s,
            &[
                (-9., 40.),
                (-7., 41.),
                (0., 42.),
                (4., 40.),
                (12., 42.),
                (13., 41.),
            ],
            y,
        );
    } else {
        s.block(BISCUIT, back, up, hi - 5.);
        glaze(s, None, back, &[up + 2.], [1.6, 3., 7.]);
        s.block(BISCUIT, [0., -14., 15., 43.], up, hi + 1.);
        s.placed(Vec2::new(0., -14.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 43.4, 16.], hi + 1., 3.)
        });
        s.block(BISCUIT, [0., -20., 34., 14.], up, hi);
        let p = Vec2::new(0., -20.);
        s.post(
            BISCUIT,
            p,
            &[(7., hi - 1.), (7., hi + 9.)],
            s.steps(24, 16, 8),
        );
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            s.light(DARK, point(p + 6.98 * v, hi + 2.6), v, [1.7, 4.4], true);
        }
        s.post(
            tone(BISCUIT, 14),
            p,
            &[(7.6, hi + 8.6), (7.6, hi + 9.4)],
            s.steps(24, 16, 8),
        );
        dome(s, [176, 166, 150], p, 6.9, hi + 9.4, 6.6);
        s.post(
            BISCUIT,
            p,
            &[(1.4, hi + 15.6), (1.4, hi + 18.6), (0., hi + 20.6)],
            8,
        );
        folk(s, &[(-6., 20.), (-5., 21.), (8., 24.)], up - 3.4);
        folk(
            s,
            &[(-14., 40.), (-12., 41.), (4., 44.), (6., 43.), (20., 42.)],
            y,
        );
    }
    for e in [-1., 1.] {
        for z in [28., 36.] {
            tree(s, Vec2::new(30. * e, z), 7., (z as usize) % 3);
        }
    }
}

/// Amalfi. It's got sixty-two steps so that you're sorry before you even get in.
pub(super) fn amalfi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let (y, up) = (0.64, 12.);
    s.block([176, 166, 150], [0., 20., 76., 72.], 0., y);
    s.block(tone(BISCUIT, 6), [0., -20., 74., 44.], 0., up);
    climb(
        s,
        [186, 178, 164],
        0.,
        14.,
        [32., 3.],
        [y, up],
        s.steps(31, 16, 6),
    );
    for x in [-7.6, 7.6] {
        s.walling(WHITE, [Vec2::new(x, 32.), Vec2::new(x, 3.)], 0.6, [0., 3.]);
        climb(
            s,
            tone(BISCUIT, 10),
            x,
            0.7,
            [32., 3.],
            [y + 1., up + 1.],
            s.steps(16, 10, 5),
        );
    }
    let new = phase == "now" || phase == "rosso";
    let hi = up + 15.;
    s.block(tone(BISCUIT, 14), [0., -24., 22., 40.], up, hi - 1.);
    s.placed(Vec2::new(0., -24.), 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 40.4, 23.], hi - 1., 4.)
    });
    // The porch: stripes. Half the coast's got lemons and half's got stripes.
    s.block(WHITE, [0., 0., 27., 6.], up + 7.6, up + 9.6);
    for t in along(26., 8) {
        for z in [-2.4, 2.6] {
            s.post(
                WHITE,
                Vec2::new(t, z),
                &[
                    (0.34, up),
                    (0.28, up + 5.),
                    (0.5, up + 5.6),
                    (0.5, up + 7.6),
                ],
                s.steps(8, 6, 4),
            );
        }
        s.light(
            DARK,
            Vec3::new(t + 1.6, up + 3.8, 3.03),
            Vec2::Y,
            [2., 3.6],
            true,
        );
    }
    if phase == "fallen" {
        for i in 0..40 {
            s.boulder(
                tone(BISCUIT, (30. * odd(i)) as i32 - 24),
                Vec2::new(-10. + 20. * odd(i), -2. + 9. * odd(i + 50)),
                up + 0.2,
                0.4 + 0.7 * odd(i + 9),
            );
        }
        folk(s, &[(-8., 40.), (-6., 41.), (3., 38.), (10., 42.)], y);
    } else if new {
        for k in 0..s.steps(12, 8, 4) {
            let n = s.steps(12, 8, 4) as f32;
            s.block(
                if k % 2 == 0 { WHITE } else { [92, 84, 78] },
                [0., -4.4, 22.4, 1.4],
                up + 15. * k as f32 / n,
                up + 15. * (k as f32 + 1.) / n,
            );
        }
        s.placed(Vec2::new(0., -4.4), 0.5 * PI, |s| {
            s.gabled(WHITE, [0., 0., 1.6, 23.], [hi, hi + 9.])
        });
        s.light(
            [206, 166, 72],
            Vec3::new(0., hi + 0.8, -3.56),
            Vec2::Y,
            [8., 5.6],
            true,
        );
        for t in along(18., 8) {
            s.light(
                [62, 92, 142],
                Vec3::new(t, up + 11., -3.66),
                Vec2::Y,
                [1.2, 2.8],
                true,
            );
        }
    } else {
        s.block(tone(BISCUIT, 14), [0., -4.4, 22.4, 1.4], up, hi);
        s.placed(Vec2::new(0., -4.4), 0.5 * PI, |s| {
            s.gabled(tone(BISCUIT, 14), [0., 0., 1.6, 23.], [hi, hi + 5.])
        });
        s.medal(DARK, Vec3::new(0., up + 12., -3.64), Vec2::Y, 1.6);
    }
    s.light(
        [92, 112, 92],
        Vec3::new(0., up, -3.6),
        Vec2::Y,
        [3., 5.4],
        false,
    );
    // The bell tower: one round tower and four little ones, in green and yellow tiles, like a cruet.
    let b = Vec2::new(-19., -4.);
    s.block(WHITE, [b.x, b.y, 8.4, 8.4], 0., up + 17.);
    for h in [up + 4., up + 11.] {
        for v in SIDES {
            s.light(DARK, point(b + 4.22 * v, h), v, [2.6, 4.4], true);
        }
    }
    let n = s.steps(16, 12, 7);
    let top = up + 17.;
    s.post(BISCUIT, b, &[(2.9, top), (2.9, top + 9.)], n);
    dome(s, [92, 142, 92], b, 3., top + 9., 3.2);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = b + 3. * Vec2::new(x, z);
            s.post(
                [214, 176, 82],
                p,
                &[(1.3, top), (1.3, top + 5.)],
                s.steps(12, 9, 5),
            );
            dome(s, [92, 142, 92], p, 1.4, top + 5., 1.7);
        }
    }
    // The cloister, called Paradise. Thin arches that cross over each other, and palms, and it's quite small.
    s.block([112, 146, 78], [-22., -24., 13., 13.], up - 0.4, up + 0.1);
    for v in SIDES {
        for t in along(15., 9) {
            let p = Vec2::new(-22., -24.) + 7.4 * v + t * v.perp();
            s.post(WHITE, p, &[(0.18, up), (0.16, up + 3.)], 5);
            if s.near() {
                let q = p + 1.7 * v.perp();
                s.beam(
                    WHITE,
                    point(p, up + 3.),
                    point(0.5 * (p + q), up + 4.6),
                    0.12,
                );
                s.beam(
                    WHITE,
                    point(q, up + 3.),
                    point(0.5 * (p + q), up + 4.6),
                    0.12,
                );
            }
        }
        let p = Vec2::new(-22., -24.) + 7.4 * v;
        s.block(
            WHITE,
            [p.x, p.y, 0.7 + 14.6 * v.y.abs(), 0.7 + 14.6 * v.x.abs()],
            up + 4.6,
            up + 6.,
        );
    }
    for (i, plan) in [
        [-28., 22., 18., 14.],
        [28., 20., 20., 16.],
        [28., 2., 18., 12.],
        [-31., 6., 11., 12.],
    ]
    .into_iter()
    .enumerate()
    {
        house(
            s,
            [
                [232, 216, 176],
                [226, 186, 142],
                [238, 230, 210],
                [216, 166, 132],
            ][i],
            plan,
            12. + 3. * odd(i),
            1.4,
            &[1.4, 5.2, 8.8],
        );
    }
    s.ring(WHITE, Vec2::new(10., 44.), [2.2, 2.8], 0., y + 0.9);
    s.post(POND, Vec2::new(10., 44.), &[(2.2, 0.), (2.2, y + 0.6)], 12);
    s.post(
        WHITE,
        Vec2::new(10., 44.),
        &[(0.7, y), (0.5, y + 2.4), (0.8, y + 2.6), (0., y + 4.4)],
        8,
    );
    folk(
        s,
        &[(-2., 44.), (-4., 46.), (14., 48.), (6., 40.), (1., 38.)],
        y,
    );
    folk(s, &[(1., 17.), (-2., 18.)], y + 0.5 * (up - y));
}

/// Paestum: it's been standing in a field for two and a half thousand years, waiting for its roof.
pub(super) fn paestum(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [214, 178, 122];
    let (l, w) = (57.4, 22.2);
    let y = 1.9;
    s.block([146, 158, 92], [0., 0., 92., 56.], 0., 0.62);
    for k in 0..3 {
        let g = 1.5 - 0.5 * k as f32;
        s.block(
            c,
            [0., 0., l + 2.6 + 2. * g, w + 2.6 + 2. * g],
            0.,
            0.64 + (y - 0.64) * (k as f32 + 1.) / 3.,
        );
    }
    let whole = phase == "whole";
    let paint: Colour = if whole { [236, 226, 200] } else { c };
    let (tall, n) = (8.9, s.steps(16, 10, 6));
    let mut ring = vec![];
    for i in 0..14 {
        let x = -0.5 * l + l * i as f32 / 13.;
        ring.extend([Vec2::new(x, -0.5 * w), Vec2::new(x, 0.5 * w)]);
    }
    for i in 1..5 {
        let z = -0.5 * w + w * i as f32 / 5.;
        ring.extend([Vec2::new(-0.5 * l, z), Vec2::new(0.5 * l, z)]);
    }
    for p in ring {
        s.post(
            paint,
            p,
            &[
                (1.04, y),
                (0.96, y + 3.4),
                (0.74, y + tall - 1.1),
                (1.24, y + tall - 0.5),
            ],
            n,
        );
        s.block(paint, [p.x, p.y, 2.6, 2.6], y + tall - 0.5, y + tall);
    }
    let top = y + tall;
    for e in [-1., 1.] {
        s.block(paint, [0., 0.5 * w * e, l + 2.2, 2.], top, top + 1.5);
        s.block(paint, [0.5 * l * e, 0., 2., w + 2.2], top, top + 1.5);
        // Blocks with three lines on. They used to be the ends of beams, and nobody told them they could stop.
        for t in along(l + 2., 27) {
            s.block(
                if whole { [52, 92, 152] } else { tone(c, -12) },
                [t, 0.5 * w * e + 0.12 * e, 0.9, 2.],
                top + 1.5,
                top + 2.9,
            );
        }
        for t in along(w + 2., 11) {
            s.block(
                if whole { [52, 92, 152] } else { tone(c, -12) },
                [0.5 * l * e + 0.12 * e, t, 2., 0.9],
                top + 1.5,
                top + 2.9,
            );
        }
        s.block(paint, [0., 0.5 * w * e, l + 2.1, 1.7], top + 1.5, top + 2.9);
        s.block(paint, [0.5 * l * e, 0., 1.7, w + 2.1], top + 1.5, top + 2.9);
        s.block(paint, [0., 0.5 * w * e, l + 3.4, 2.8], top + 2.9, top + 3.5);
        s.block(paint, [0.5 * l * e, 0., 2.8, w + 3.4], top + 2.9, top + 3.5);
        s.gable(paint, [0.5 * l * e, 0., 1.6, w + 3.], top + 3.5, 3.4);
    }
    // Inside there's a room for her, with two rows of thin ones on top of two rows of fat ones.
    let room = if whole { tall + 2. } else { 2.4 };
    for e in [-1., 1.] {
        s.walling(
            paint,
            [Vec2::new(-20., 6.2 * e), Vec2::new(20., 6.2 * e)],
            1.1,
            [y - 0.1, y + room],
        );
        for t in along(24., 7) {
            s.post(
                paint,
                Vec2::new(t, 2.6 * e),
                &[(0.72, y), (0.52, y + 5.6), (0.8, y + 6.)],
                s.steps(10, 8, 5),
            );
            if whole || t.abs() < 9. {
                s.post(
                    paint,
                    Vec2::new(t, 2.6 * e),
                    &[(0.44, y + 6.8), (0.34, y + 9.6)],
                    s.steps(8, 6, 4),
                );
            }
        }
        s.block(paint, [0., 2.6 * e, 24.6, 1.], y + 6., y + 6.8);
    }
    if whole {
        s.ridged(TILE, [0., 0., l + 4., w + 4.], top + 3.4, 3.8);
        folk(
            s,
            &[(36., -3.), (37., 1.), (38., 4.), (39., -1.), (41., 2.)],
            0.65,
        );
        s.block(c, [43., 0., 3.4, 14.], 0., 1.9);
    } else if phase == "marsh" {
        for (x, z, r) in [
            (-36., 20., 6.),
            (30., 21., 7.),
            (6., -21., 5.),
            (-24., -22., 4.),
        ] {
            s.polygon(
                [92, 106, 82],
                &(0..9)
                    .map(|i| {
                        Vec2::new(x, z)
                            + r * (0.7 + 0.5 * odd(i)) * Vec2::from_angle(TAU * i as f32 / 9.)
                    })
                    .collect::<Vec<_>>(),
                0.,
                0.66,
            );
        }
        // Buffaloes. They're the only ones who like it. They make the cheese, but nobody's thanked them.
        for (x, z) in [
            (-33., 19.),
            (-37., 21.),
            (29., 20.),
            (33., 22.),
            (-10., 20.),
        ] {
            let k: Colour = [62, 56, 54];
            s.boulder(k, Vec2::new(x, z), 1.5, 0.75);
            s.boulder(k, Vec2::new(x - 0.9, z), 1.5, 0.7);
            s.boulder(k, Vec2::new(x + 1.1, z), 1.6, 0.42);
            for (a, b) in [(-1.2, -0.35), (0.3, -0.35), (-1.2, 0.35), (0.3, 0.35)] {
                s.block(k, [x + a, z + b, 0.24, 0.24], 0.4, 1.3);
            }
        }
        for i in 0..9 {
            tree(
                s,
                Vec2::new(-28. + 56. * odd(i), if i % 2 == 0 { 25. } else { -25. }),
                5. + 2. * odd(i),
                i,
            );
        }
    } else if phase == "war" {
        // There's a war on, and nobody's to shoot at it. So they've put the tents in it.
        for x in [-12., 0., 12.] {
            s.block([146, 146, 104], [x, 0., 7., 4.], y - 0.1, y + 1.2);
            s.ridged([156, 156, 112], [x, 0., 7.4, 4.6], y + 1.2, 1.4);
        }
        for (x, z) in [(28., 21.), (-20., 21.), (6., -22.)] {
            s.block([146, 146, 104], [x, z, 9., 6.], 0., 1.9);
            s.ridged([156, 156, 112], [x, z, 9.6, 6.8], 1.9, 2.);
            s.block(WHITE, [x, z + 3.42, 1.8, 0.05], 0.7, 1.9);
            s.block([196, 42, 42], [x, z + 3.46, 0.4, 0.05], 0.8, 1.8);
            s.block([196, 42, 42], [x, z + 3.46, 1.2, 0.05], 1.14, 1.46);
        }
        folk(
            s,
            &[(33., 18.), (24., 17.), (-14., 18.), (38., 4.), (36., -6.)],
            0.65,
        );
    } else {
        folk(
            s,
            &[
                (34., 4.),
                (35., 5.),
                (-6., 18.),
                (12., 17.),
                (13., 18.),
                (-34., -8.),
            ],
            0.65,
        );
    }
}
