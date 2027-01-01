//! Things in a field: two graves, a palm, and a bullring. It was a field.
use super::*;

/// The Dolmen of Menga. The lid weighs more than a jumbo jet, and they hadn't got the wheel.
pub(super) fn menga(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [196, 176, 142];
    let y = 0.66;
    s.block([176, 162, 112], [-6., 0., 92., 70.], 0., 0.63);
    // The way in's at +x, looking at a mountain that looks like a lady lying down.
    let (long, half) = (27.5, 3.);
    let x0 = -15.;
    let bare = phase == "building";
    for i in 0..12 {
        for e in [-1., 1.] {
            let x = x0 + 1.2 + 2.3 * i as f32;
            let w = half * (1. - 0.45 * ((i as f32 - 3.4) / 8.6).max(0.).powi(2));
            s.block(
                tone(c, (10. * odd(i + 20 * usize::from(e > 0.))) as i32 - 5),
                [x, w * e, 2.2, 1.1],
                0.,
                3.9 + 0.3 * odd(i),
            );
        }
    }
    s.block(c, [x0 - 0.4, 0., 1.1, 6.4], 0., 4.);
    for x in [-9., -3., 3.] {
        s.block(tone(c, -8), [x, 0., 1.1, 1.3], 0., 3.9);
    }
    for (i, w) in [6.6, 6.2, 5.8, 6., 5.6].into_iter().enumerate() {
        let x = x0 + 2.8 + 6. * i as f32;
        if bare && i == 4 {
            // The last one. It's on logs, and everybody's got hold of the string.
            s.block(c, [x + 22., 0., 6.4, w], 1.2, 2.9);
            for k in 0..6 {
                s.beam(
                    [142, 106, 72],
                    Vec3::new(x + 19.4 + k as f32, 0.9, -3.6),
                    Vec3::new(x + 19.4 + k as f32, 0.9, 3.6),
                    0.3,
                );
            }
            for z in [-1.4, 1.4] {
                s.beam(
                    [206, 186, 146],
                    Vec3::new(x + 18.8, 2., z),
                    Vec3::new(x + 6., 1.7, z),
                    0.07,
                );
                for k in 0..7 {
                    folk(s, &[(x + 7. + 1.6 * k as f32, z + 0.4 * z.signum())], y);
                }
            }
            continue;
        }
        s.block(
            tone(c, (i % 2) as i32 * 7 - 6),
            [x, 0., 5.9, w + 1.6],
            3.9,
            5.3,
        );
    }
    if !bare {
        // They put a hill on top, so it's a cave. It's fifty metres across, and it's cool in there. There's a well at the back, and nobody knows why.
        let n = s.steps(30, 20, 12);
        for k in 0..6 {
            let r = 25. - 3.4 * k as f32;
            let [lo, hi] = [k, k + 1].map(|k| 1.25 * k as f32);
            let ring: Vec<Vec2> = (0..=n)
                .map(|i| {
                    let a = 0.13
                        + 0.02 * k as f32
                        + (TAU - 0.26 - 0.04 * k as f32) * i as f32 / n as f32;
                    Vec2::new(-6., 0.) + r * Vec2::from_angle(-a)
                })
                .collect();
            for w in ring.windows(2) {
                let mid = 0.5 * (w[0] + w[1]);
                let col = tone([142, 156, 86], 5 * (k % 2) as i32 - (4. * odd(k)) as i32);
                if mid.y.abs() > 4.6 || mid.x < x0 {
                    let inner = |p: Vec2| Vec2::new(p.x.clamp(x0 - 1., 12.), p.y.clamp(-4.2, 4.2));
                    s.polygon(col, &[w[0], w[1], inner(w[1]), inner(w[0])], lo, hi + 0.01);
                }
            }
        }
        s.block([146, 160, 88], [-6., 0., 26., 9.6], 5.3, 7.5);
        s.block([176, 152, 112], [16., 0., 9., 4.6], 0., y);
        if phase == "used" {
            for (x, z) in [(20., 4.), (22., 2.), (23., 5.), (18., -4.), (19., -5.)] {
                folk(s, &[(x, z)], y);
            }
            s.post(
                [232, 132, 52],
                Vec2::new(17.6, 1.4),
                &[(0.4, y), (0.24, y + 0.7), (0., y + 1.1)],
                6,
            );
        } else {
            for (x, z) in [(20., 3.), (21., 4.), (24., -4.), (15., 0.4)] {
                folk(s, &[(x, z)], y);
            }
            s.block([152, 126, 92], [23., 8., 0.12, 0.12], 0.4, y + 1.);
            s.block(WHITE, [23., 8., 0.1, 1.5], y + 0.9, y + 1.8);
        }
    } else {
        for i in 0..22 {
            let e = if i % 2 == 0 { 1. } else { -1. };
            s.boulder(
                [166, 142, 106],
                Vec2::new(-26. + 34. * odd(i), e * (9. + 6. * odd(i + 8))),
                0.4,
                1. + 1.2 * odd(i + 16),
            );
        }
        folk(s, &[(-4., 7.), (-9., -7.), (4., 8.)], y);
    }
    let _ = long;
    for (i, (x, z)) in [
        (-44., 26.),
        (-46., -20.),
        (-30., 31.),
        (34., 28.),
        (36., -28.),
        (-20., -31.),
    ]
    .into_iter()
    .enumerate()
    {
        // Olives. They're like that when they're born.
        s.post(
            [126, 112, 92],
            Vec2::new(x, z),
            &[(0.7, 0.4), (0.4, 1.9)],
            7,
        );
        s.boulder([132, 146, 108], Vec2::new(x, z), 3., 2. + 0.6 * odd(i));
    }
}

/// The Naveta d'Es Tudons. It's a boat, upside down, made of stones, and it's full of people.
pub(super) fn tudons(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [214, 202, 172];
    let y = 0.64;
    s.block([156, 160, 96], [0., 0., 58., 46.], 0., 0.62);
    // The flat end's at -x with a hole you crawl in. The round end's at +x.
    let rows = 9;
    let whole = phase != "broken";
    let top = if whole { 4.6 } else { 3.2 };
    let n = s.steps(12, 8, 5);
    for r in 0..rows {
        let [lo, hi] = [r, r + 1].map(|k| 0.6 + top * k as f32 / rows as f32);
        let t = r as f32 / rows as f32;
        let (l, w) = (7.2 - 0.9 * t, 3.2 - 1. * t);
        let mut ring = vec![
            Vec2::new(-l, -0.92 * w),
            Vec2::new(-l, 0.92 * w),
            Vec2::new(l - w - 1., w),
        ];
        ring.extend((1..n).map(|i| {
            let a = 0.5 * PI - PI * i as f32 / n as f32;
            Vec2::new(l - w - 1. + (w + 1.) * a.cos(), w * a.sin())
        }));
        ring.push(Vec2::new(l - w - 1., -w));
        s.polygon(
            tone(c, if r % 2 == 0 { 0 } else { -9 }),
            &ring,
            if r == 0 { 0. } else { lo },
            hi,
        );
        if s.near() && r + 1 < rows {
            for i in 0..9 {
                let x = -l + 0.6 + 1.25 * i as f32 + 0.5 * (r % 2) as f32;
                for e in [-1., 1.] {
                    s.block(tone(c, -34), [x, (w + 0.005) * e, 0.06, 0.05], lo, hi);
                }
            }
        }
    }
    s.square_pane(DARK, Vec3::new(-7.24, 0.7, 0.), Vec2::NEG_X, [0.6, 0.7]);
    if !whole {
        for i in 0..16 {
            let a = Vec2::from_angle(TAU * odd(i)) * Vec2::new(9.6, 5.4);
            s.boulder(tone(c, -10), a, 0.4, 0.4 + 0.4 * odd(i + 7));
        }
        // Nobody'd go near it. There's a goat.
        s.block([226, 220, 206], [2., 0., 0.9, 0.4], 4.3, 4.8);
        s.block([226, 220, 206], [2.6, 0., 0.3, 0.24], 4.7, 5.1);
        for (x, z) in [(1.7, -0.14), (1.7, 0.14), (2.3, -0.14), (2.3, 0.14)] {
            s.rod(
                [226, 220, 206],
                Vec3::new(x, 3.7, z),
                Vec3::new(x, 4.4, z),
                0.05,
            );
        }
        for i in 0..7 {
            s.boulder(
                [112, 132, 72],
                Vec2::new(-4. + 1.4 * i as f32, 1.6 * odd(i) - 0.8),
                3.7,
                0.5,
            );
        }
    }
    if phase == "new" {
        // You put them in downstairs, and when they'd got thin they went upstairs. There were about a hundred. They've all got their buttons.
        folk(
            s,
            &[
                (-9., 0.6),
                (-9.6, -0.6),
                (-10.4, 1.4),
                (-11., 0.),
                (-12., 2.),
            ],
            y,
        );
        s.beam(
            [206, 196, 172],
            Vec3::new(-8.9, y + 0.5, 0.),
            Vec3::new(-7.5, y + 0.4, 0.),
            0.2,
        );
    } else if phase == "now" {
        folk(s, &[(-12., 3.), (-13., 4.), (-9., 0.)], y);
        let n = s.steps(40, 24, 12);
        for i in 0..n {
            let [a, b] = [i, i + 1]
                .map(|k| Vec2::from_angle(TAU * k as f32 / n as f32) * Vec2::new(19., 15.));
            if a.x > -17.6 {
                s.beam(tone(c, -14), point(a, 0.9), point(b, 0.9), 0.36);
            }
        }
    }
    for (i, (x, z)) in [(-24., -18.), (22., 18.), (24., -16.), (-20., 19.)]
        .into_iter()
        .enumerate()
    {
        // The wind's always from the north, so the trees are all leaving.
        let p = Vec2::new(x, z);
        s.beam(
            [122, 106, 86],
            point(p, 0.4),
            point(p + Vec2::new(0.8, 0.6), 2.4),
            0.2,
        );
        s.boulder(
            [92, 116, 72],
            p + Vec2::new(1.7, 1.2),
            2.8,
            1.3 + 0.3 * odd(i),
        );
        s.boulder([92, 116, 72], p + Vec2::new(2.9, 2.), 3., 1.);
    }
}

/// The Imperial Palm, Elche. They grow one trunk. This one had a think, and grew seven more.
pub(super) fn elche(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([196, 172, 132], [0., 0., 92., 78.], 0., 0.64);
    // The water comes down a ditch. You got it for so many minutes, and a man shouted.
    s.girder(
        [186, 172, 146],
        1.9,
        Vec3::new(-46., 0.8, 20.),
        Vec3::new(46., 0.8, 17.),
        [0.3, 0.3],
    );
    s.girder(
        POND,
        1.1,
        Vec3::new(-46., 0.86, 20.),
        Vec3::new(46., 0.86, 17.),
        [0.4, 0.4],
    );
    let n = s.steps(64, 40, 18);
    for i in 0..64 {
        // They're in rows, round square fields. It was like that when it was Africa's.
        let p = match i % 4 {
            0 => Vec2::new(-42. + 5.2 * (i / 4) as f32, -34. + 0.8 * odd(i)),
            1 => Vec2::new(-42. + 5.2 * (i / 4) as f32, 34. - 0.8 * odd(i)),
            2 => Vec2::new(-42. + 0.8 * odd(i), -31. + 4. * (i / 4) as f32),
            _ => Vec2::new(42. - 0.8 * odd(i), -31. + 4. * (i / 4) as f32),
        };
        if i < n || i % 9 == 0 {
            palm(
                s,
                p,
                0.5,
                if i == 0 { 19. } else { 10. + 8. * odd(i + 70) },
                i,
            );
        }
    }
    if phase == "garden" {
        for k in 0..5 {
            for t in along(60., s.steps(12, 8, 4)) {
                s.boulder([112, 146, 76], Vec2::new(t, -24. + 7. * k as f32), 0.5, 0.9);
            }
        }
        // Up the tree with a rope round him and it. He's tying it shut, so the leaves come out white. It's for Easter.
        let p = Vec2::new(-20., 4.);
        s.beam([142, 116, 86], point(p, 0.4), point(p, 13.), 0.26);
        for i in 0..7 {
            let v = Vec2::from_angle(TAU * i as f32 / 7.);
            s.beam(
                [206, 206, 142],
                point(p + 0.6 * v, 13.),
                point(p, 17.4),
                0.2,
            );
        }
        s.boulder([92, 82, 112], p + Vec2::new(0.6, 0.), 12., 0.4);
        s.boulder([206, 166, 132], p + Vec2::new(0.6, 0.), 12.8, 0.2);
        s.beam(
            [92, 82, 112],
            point(p + Vec2::new(0.6, 0.), 11.8),
            point(p, 11.2),
            0.12,
        );
        folk(s, &[(-17., 6.), (-16., 5.), (10., 12.)], y);
        palm(s, Vec2::ZERO, 0.5, 4.6, 5);
    } else {
        // It's nearly two hundred. It's got sticks to lean on, like anybody.
        let trunk: Colour = [132, 110, 84];
        s.post(
            trunk,
            Vec2::ZERO,
            &[(0.7, 0.4), (0.46, 1.4), (0.5, 2.), (0.9, 2.6)],
            10,
        );
        palm(s, Vec2::ZERO, 0.5, 14.6, 0);
        for i in 0..7 {
            let v = Vec2::from_angle(TAU * i as f32 / 7.);
            let h = 11. + 2.4 * odd(i + 12);
            s.beam(trunk, Vec3::new(0., 2.2, 0.), point(1.7 * v, 3.2), 0.26);
            s.beam(trunk, point(1.7 * v, 3.1), point(2.7 * v, h), 0.23);
            crown(s, 2.7 * v, h, i);
            if i % 2 == 0 {
                s.beam(
                    [112, 122, 116],
                    point(4.4 * v, 0.4),
                    point(2.2 * v, 7.4),
                    0.08,
                );
            }
        }
        s.ring([186, 172, 146], Vec2::ZERO, [5.4, 5.8], 0., y + 0.5);
        for i in 0..s.steps(26, 16, 6) {
            let a = Vec2::from_angle(TAU * odd(i)) * (12. + 14. * odd(i + 33));
            if (a.y - 18.).abs() < 3. {
                continue;
            }
            if i % 3 == 0 {
                s.boulder([112, 142, 96], a, 0.6, 0.7 + 0.4 * odd(i));
            } else {
                s.post(
                    [92, 136, 98],
                    a,
                    &[
                        (0.24, 0.5),
                        (0.3, 1.8 + 1.6 * odd(i)),
                        (0., 2.2 + 1.6 * odd(i)),
                    ],
                    6,
                );
            }
        }
        s.post(POND, Vec2::new(17., -8.), &[(4.6, 0.), (4.6, y + 0.1)], 14);
        s.ring(
            [186, 172, 146],
            Vec2::new(17., -8.),
            [4.6, 5.1],
            0.,
            y + 0.4,
        );
        if phase == "empress" {
            // The Empress has come. The gardener said it was hers. She's given it her name, and she's gone home on a boat.
            folk(s, &[(7.4, 1.), (8.4, 0.), (9.4, 1.4), (9., 2.6)], y);
            s.post(
                [42, 40, 46],
                Vec2::new(7.4, 1.8),
                &[
                    (0.7, y),
                    (0.24, y + 1.),
                    (0.26, y + 1.4),
                    (0.13, y + 1.5),
                    (0.15, y + 1.75),
                    (0., y + 1.85),
                ],
                9,
            );
            s.post(
                [232, 226, 214],
                Vec2::new(7.4, 1.8),
                &[(0.9, y + 2.1), (0., y + 2.5)],
                9,
            );
        } else {
            folk(s, &[(7.4, 1.), (8., 2.), (-7., 6.), (13., -14.)], y);
        }
    }
}

/// Almadén. It's got six sides, and people live in it, and on Sundays there's a bull in the yard.
pub(super) fn almaden(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([196, 170, 132], [0., 0., 104., 92.], 0., 0.64);
    let (out, inn) = (35., 25.);
    let at = |i: usize, r: f32| r * Vec2::from_angle(TAU * (i as f32 + 0.5) / 6.);
    let lime: Colour = [240, 234, 220];
    s.post(
        [222, 190, 132],
        Vec2::ZERO,
        &[(20.4, 0.), (20.4, y + 0.02)],
        6,
    );
    for i in 0..6 {
        let [a, b] = [at(i, out), at(i + 1, out)];
        let [c, d] = [at(i, inn), at(i + 1, inn)];
        s.polygon(lime, &[a, b, d, c].map(|p| Vec2::new(p.x, p.y)), 0., 6.8);
        let v = (0.5 * (a + b)).normalize();
        let w = (b - a).normalize();
        let mid = 0.866 * 0.5 * (out + inn) * v;
        s.placed(mid, w.to_angle(), |s| {
            s.ridged(TILE, [0., 0., 0.5 * (out + inn) + 3., 9.6], 6.8, 2.2);
            for x in along(26., 4) {
                // A chimney each. There are twenty-four, and at dinner time it looks as if the bull's on fire.
                s.block(lime, [x, 1.4, 1.3, 1.], 7.6, 10.6);
                s.block(TILE, [x, 1.4, 1.6, 1.3], 10.6, 10.9);
            }
        });
        let face = 0.866 * out * v;
        let back = 0.866 * inn * v;
        for t in along(28., 8) {
            for h in [1.6, 4.4] {
                if i == 1 && t.abs() < 3. {
                    continue;
                }
                s.square_pane(DARK, point(face + 0.04 * v + t * w, h), v, [0.9, 1.3]);
            }
        }
        for t in along(24., s.steps(9, 7, 4)) {
            // The good seats: they're outside your front door, upstairs.
            let q = back - 1.4 * v + t * w;
            s.beam(OAK, point(q, y + 2.), point(q, 6.6), 0.1);
        }
        let ends = [back - 1.4 * v - 12.4 * w, back - 1.4 * v + 12.4 * w];
        s.beam(OAK, point(ends[0], 4.8), point(ends[1], 4.8), 0.08);
        for k in 0..3 {
            let r = 0.866 * inn - 1. - 1.1 * k as f32;
            let l = 0.577 * r;
            let p = [
                r * v - l * w,
                r * v + l * w,
                (r - 1.1) * v + (l - 0.63) * w,
                (r - 1.1) * v - (l - 0.63) * w,
            ];
            s.polygon([206, 190, 160], &p, 0., 3. - 0.8 * k as f32);
        }
        let [a, b] = [at(i, 19.6), at(i + 1, 19.6)];
        s.beam([172, 62, 46], point(a, y + 0.7), point(b, y + 0.7), 0.16);
        s.beam([172, 62, 46], point(a, y + 1.3), point(b, y + 1.3), 0.12);
    }
    let v = (at(1, 1.) + at(2, 1.)).normalize();
    let g = 0.866 * out * v;
    s.block([222, 186, 122], [g.x, g.y, 7., 1.4], 0., 8.6);
    s.light(OAK, point(g + 0.74 * v, y), v, [3., 4.4], true);
    if phase == "bull" {
        let p = Vec2::new(3., 2.);
        let c: Colour = [42, 36, 36];
        s.block(c, [p.x, p.y, 2.2, 0.9], y + 0.7, y + 1.8);
        s.block(c, [p.x + 1.3, p.y, 0.8, 0.6], y + 1., y + 1.7);
        s.boulder(c, p + Vec2::new(0.7, 0.), y + 1.8, 0.4);
        for (x, z) in [(-0.8, -0.3), (0.8, -0.3), (0.8, 0.3), (-0.8, 0.3)] {
            s.rod(
                c,
                point(p + Vec2::new(x, z), y),
                point(p + Vec2::new(x, z), y + 0.8),
                0.1,
            );
        }
        for e in [-1., 1.] {
            s.beam(
                WHITE,
                point(p + Vec2::new(1.6, 0.26 * e), y + 1.7),
                point(p + Vec2::new(1.9, 0.6 * e), y + 2.),
                0.06,
            );
        }
        folk(s, &[(8., 2.4), (-9., -8.), (-10., 9.)], y);
        s.block([206, 72, 96], [7.4, 2.2, 0.1, 1.3], y + 0.4, y + 1.4);
        for i in 0..s.steps(36, 24, 10) {
            let a = Vec2::from_angle(TAU * (i as f32 + 0.3) / 36.) * 20.;
            folk(s, &[(a.x, a.y)], 2.3);
        }
    } else {
        for (x, z) in [(-9., 5.), (-6., 9.), (7., -8.), (11., 3.)] {
            s.post(
                [226, 222, 212],
                Vec2::new(x, z),
                &[(0.7, y + 0.7), (0.7, y + 0.8)],
                10,
            );
            s.rod(DARK, Vec3::new(x, y, z), Vec3::new(x, y + 2.4, z), 0.04);
            s.post(
                [232, 214, 162],
                Vec2::new(x, z),
                &[(1.5, y + 2.2), (0., y + 2.8)],
                8,
            );
            folk(s, &[(x + 0.9, z), (x - 0.9, z + 0.2)], y);
        }
    }
    if phase == "homes" {
        for i in 0..5 {
            let a = at(4, 14.) + Vec2::new(2.2 * i as f32 - 5., 2.);
            s.block(
                [[232, 230, 224], [142, 166, 196], [206, 132, 122]][i % 3],
                [a.x, a.y, 1.2, 0.06],
                y + 1.2,
                y + 2.2,
            );
        }
        let a = at(4, 14.);
        s.rod(
            [206, 200, 186],
            Vec3::new(a.x - 7., y + 2.24, a.y + 2.),
            Vec3::new(a.x + 7., y + 2.24, a.y + 2.),
            0.03,
        );
    }
    for (i, (x, z)) in [(-44., 34.), (44., -34.), (-45., -30.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + 3. * odd(i), i);
    }
    folk(s, &[(g.x + 3., g.y + 5.), (g.x - 2., g.y + 6.)], y);
}
