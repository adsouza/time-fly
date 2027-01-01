//! The ones you have to bend down for.
use super::*;

/// San Giovanni degli Eremiti, Palermo: a church with five red hats, that weren't.
pub(super) fn eremiti(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    let c: Colour = [206, 184, 138];
    let hat: Colour = match phase {
        "now" => [186, 72, 62],
        _ => [204, 178, 140],
    };
    s.block([122, 146, 78], [0., 0., 62., 52.], 0., 0.63);
    s.block(c, [-3., 0., 15., 8.4], 0., 8.4);
    s.block(c, [7.4, 0., 6., 17.], 0., 8.6);
    for (p, r, lo) in [
        (Vec2::new(-6.8, 0.), 3.3, 8.4),
        (Vec2::new(0.4, 0.), 3.3, 8.4),
        (Vec2::new(7.4, 0.), 2.4, 9.6),
        (Vec2::new(7.4, 6.), 2.1, 8.6),
    ] {
        s.block(c, [p.x, p.y, 2. * r + 0.4, 2. * r + 0.4], lo - 0.4, lo + 1.);
        dome(s, hat, p, r, lo + 1., 1.12 * r);
    }
    for e in [-1., 1.] {
        for t in [-8., -5., -2., 1.] {
            s.light(
                DARK,
                Vec3::new(t, 5., 4.22 * e),
                Vec2::Y * e,
                [0.9, 2.2],
                true,
            );
        }
        s.light(
            DARK,
            Vec3::new(7.4, 4., 8.52 * e),
            Vec2::Y * e,
            [1., 2.6],
            true,
        );
    }
    s.light(OAK, Vec3::new(-10.52, y, 0.), Vec2::NEG_X, [1.6, 3.2], true);
    for z in [-5.6, 0., 5.6] {
        s.post(
            c,
            Vec2::new(10.4, z),
            &[(1.7, 0.), (1.7, 6.4), (0., 8.)],
            s.steps(12, 9, 6),
        );
    }
    // The tower's a square one with a hat as well. That's the fifth.
    let b = Vec2::new(7.4, -6.2);
    s.block(c, [b.x, b.y, 5.6, 5.6], 0., 16.);
    for v in SIDES {
        s.light(DARK, point(b + 2.82 * v, 10.6), v, [2., 4.2], true);
        s.light(tone(c, -24), point(b + 2.81 * v, 9.8), v, [3.2, 5.6], true);
    }
    dome(s, hat, b, 2.5, 16., 2.8);
    // The cloister's got its roof off, and the arches are standing about in pairs, with nothing to do.
    let at = Vec2::new(-14., -14.);
    if phase != "ruin" || s.near() {
        for v in SIDES {
            for t in along(15., 8) {
                let p = at + 7.5 * v + t * v.perp();
                for d in [-0.24, 0.24] {
                    s.post(
                        WHITE,
                        p + d * v,
                        &[(0.11, y - 0.1), (0.1, y + 1.7), (0.22, y + 2.)],
                        6,
                    );
                }
                s.block(c, [p.x, p.y, 0.8, 0.8], y + 2., y + 2.2);
                let q = p + 1.875 * v.perp();
                s.beam(c, point(p, y + 2.2), point(0.5 * (p + q), y + 3.5), 0.2);
                s.beam(c, point(q, y + 2.2), point(0.5 * (p + q), y + 3.5), 0.2);
            }
        }
    }
    s.ring(c, at, [0.8, 1.2], 0., y + 0.8);
    match phase {
        "mosque" => {}
        "ruin" => {
            for i in 0..16 {
                s.boulder(
                    [92, 122, 66],
                    Vec2::new(-24. + 40. * odd(i), 10. + 12. * odd(i + 40)),
                    y + 0.4,
                    0.7 + 1.1 * odd(i),
                );
            }
            for (i, z) in [-3., 1., 3.6].into_iter().enumerate() {
                s.boulder([92, 122, 66], Vec2::new(-3. + 3. * i as f32, z), 8.6, 0.8);
            }
            folk(s, &[(-14., 7.)], y);
        }
        _ => {
            for (i, (x, z)) in [
                (-20., 8.),
                (-13., 12.),
                (-4., 11.),
                (4., 14.),
                (-23., -4.),
                (14., 10.),
                (-10., -13.),
                (-17., -10.),
            ]
            .into_iter()
            .enumerate()
            {
                if i % 2 == 0 {
                    s.post(
                        [122, 100, 72],
                        Vec2::new(x, z),
                        &[(0.26, 0.4), (0.2, y + 5. + i as f32 * 0.4)],
                        6,
                    );
                    for k in 0..s.steps(9, 7, 4) {
                        let v = Vec2::from_angle(TAU * k as f32 / s.steps(9, 7, 4) as f32);
                        let top = y + 5. + i as f32 * 0.4;
                        s.beam(
                            [92, 132, 72],
                            point(Vec2::new(x, z), top),
                            point(Vec2::new(x, z) + 1.9 * v, top + 0.2),
                            0.12,
                        );
                    }
                } else {
                    // Oranges. You're not supposed to. I did.
                    s.boulder([72, 112, 62], Vec2::new(x, z), y + 1.9, 1.5);
                    for k in 0..6 {
                        s.boulder(
                            [232, 142, 52],
                            Vec2::new(x, z) + 1.4 * Vec2::from_angle(k as f32),
                            y + 1.7 + 0.5 * odd(k),
                            0.17,
                        );
                    }
                }
            }
            folk(s, &[(-14., 6.6), (-15., 7.4), (-2., 7.), (10., 14.)], y);
        }
    }
}

/// Matera. It's not a town on a hill, it's a hill with a town in it. The roofs are roads.
pub(super) fn matera(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [206, 190, 156];
    // Steps of rock going up away from you, and every step's got doors in.
    let tier = |k: usize| (26. - 11. * k as f32, 1. + 4.4 * k as f32);
    let n = 7;
    s.block(rock, [0., 34., 84., 16.], -6., 0.7);
    for k in 0..n {
        let (z, h) = tier(k);
        let end = if k + 1 == n { -58. } else { -52. };
        s.block(
            tone(rock, (4 * (k % 3)) as i32 - 4),
            [0., 0.5 * (z + end), 84., z - end],
            -6.,
            h,
        );
    }
    let lit = phase != "empty";
    let mut spot = vec![];
    for k in 1..n {
        let (z, h) = tier(k);
        let lo = h - 4.4;
        for (i, t) in along(80., 11).enumerate() {
            let seed = 13 * k + i;
            let x = t + 2.4 * odd(seed) - 1.2;
            let wide = 5. + 1.9 * odd(seed + 5);
            // Some of them have got a front built on, so that they look like a house. It's like a mask.
            if odd(seed + 2) > 0.3 {
                let out = 2.4 + 2.6 * odd(seed + 3);
                let hi = lo + 3.9 + if odd(seed + 9) > 0.62 { 3. } else { 0. };
                let c = tone([222, 206, 172], (26. * odd(seed + 1)) as i32 - 16);
                s.block(c, [x, z + 0.5 * out - 0.4, wide, out + 0.8], lo - 0.5, hi);
                if odd(seed + 6) > 0.4 {
                    s.placed(Vec2::new(x, z + 0.5 * out - 0.4), 0.5 * PI, |s| {
                        s.gabled(TILE, [0., 0., out + 1., wide + 0.3], [hi, hi + 1.4])
                    });
                } else {
                    s.post(
                        c,
                        Vec2::new(x, z + 0.5 * out - 0.4),
                        &[(0.49 * wide.min(out + 0.8), hi), (0., hi + 0.7)],
                        8,
                    );
                }
                s.light(
                    DARK,
                    Vec3::new(x - 0.9, lo + 0.05, z + out + 0.02),
                    Vec2::Y,
                    [1.3, 2.4],
                    true,
                );
                s.square_pane(
                    if lit { [232, 192, 102] } else { DARK },
                    Vec3::new(x + 1.3, lo + 1.7, z + out + 0.02),
                    Vec2::Y,
                    [0.7, 0.9],
                );
                spot.push((x, z + out + 1.4, lo));
            } else {
                s.light(
                    DARK,
                    Vec3::new(x, lo + 0.05, z + 0.03),
                    Vec2::Y,
                    [2.4, 3.1],
                    true,
                );
                spot.push((x, z + 1.6, lo));
            }
        }
    }
    let (_, top) = tier(n - 1);
    // On top there's a church, that's on top of the holes, so that somebody's in charge.
    s.block(WHITE, [8., -48., 13., 9.], top - 0.5, top + 8.);
    s.ridged(TILE, [8., -48., 13.4, 9.8], top + 8., 2.6);
    s.block(WHITE, [17., -47., 4., 4.], top - 0.5, top + 20.);
    s.ridged(TILE, [17., -47., 4.6, 4.6], top + 20., 2.2);
    for v in SIDES {
        s.light(
            DARK,
            point(Vec2::new(17., -47.) + 2.02 * v, top + 15.),
            v,
            [1.2, 2.8],
            true,
        );
    }
    for x in [-30., 26.] {
        let m = s.steps(24, 14, 7);
        climb(s, tone(rock, -12), x, 2.6, [38., -40.], [0.7, top], m);
    }
    match phase {
        "full" => {
            // Eleven people, a donkey, two pigs and some hens, and one plate. They're all in there. They come out to talk.
            let mut near = spot.iter().enumerate();
            for (i, (x, z, lo)) in near.by_ref() {
                if i % 2 == 0 {
                    folk(s, &[(*x, *z), (x + 1., z + 0.2)], lo + 0.05);
                }
                if i % 7 == 3 && s.near() {
                    let d: Colour = [132, 122, 112];
                    s.boulder(d, Vec2::new(x - 1.6, *z), lo + 1., 0.42);
                    s.boulder(d, Vec2::new(x - 2.2, *z), lo + 1., 0.4);
                    s.boulder(d, Vec2::new(x - 1., *z), lo + 1.5, 0.24);
                    for a in [-2.3, -1.5] {
                        s.block(d, [x + a, *z, 0.14, 0.3], *lo, lo + 0.9);
                    }
                }
            }
        }
        "empty" => {
            folk(s, &[(-6., 36.)], 0.72);
            for i in 0..8 {
                let (x, z, lo) = spot[i * 7 % spot.len()];
                s.boulder([102, 126, 72], Vec2::new(x + 0.8, z), lo + 0.3, 0.7);
            }
        }
        "caves" => {}
        _ => {
            for i in 0..14 {
                let (x, z, lo) = spot[i * 5 % spot.len()];
                folk(s, &[(x, z)], lo + 0.05);
                if i % 3 == 0 {
                    s.post(
                        WHITE,
                        Vec2::new(x + 1.6, z),
                        &[(1.1, lo + 2.1), (0., lo + 2.7)],
                        8,
                    );
                    s.rod(
                        OAK,
                        Vec3::new(x + 1.6, lo, z),
                        Vec3::new(x + 1.6, lo + 2.2, z),
                        0.05,
                    );
                }
            }
        }
    }
}

/// Castel del Monte. It's got eight sides, eight towers with eight sides, eight rooms, and then the same upstairs.
pub(super) fn monte(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [226, 210, 172];
    let rim = |r: f32, turn: f32, i: usize| r * Vec2::from_angle(TAU * (i as f32 + turn) / 8.);
    // The hill. It isn't a very big one, but you can see it from everywhere, which was probably the reason.
    let high = |p: Vec2| 0.7 + 4.6 * (1. - (p.length() - 32.) / 34.).clamp(0., 1.);
    s.land(
        Vec2::new(68., 68.),
        [s.steps(56, 36, 18), s.steps(56, 36, 18)],
        high,
        |p, _| {
            Some(if p.length() < 34. {
                [196, 184, 152]
            } else {
                tone(
                    TURF,
                    (16. * odd((p.x * 2.) as i32 as usize % 53)) as i32 - 6,
                )
            })
        },
    );
    let y = 5.3;
    let r = 20.6;
    let hi = y + 20.;
    let part = phase == "building";
    for i in 0..8 {
        let [a, b] = [rim(r, 0., i), rim(r, 0., i + 1)];
        let [p, q] = [rim(10., 0., i), rim(10., 0., i + 1)];
        let top = if part { y + 7. + 6. * odd(i) } else { hi };
        s.polygon(c, &[a, b, q, p], 0., top);
        let out = (a + b).normalize();
        let mid = 0.5 * (a + b) + 0.03 * out;
        s.walling(tone(c, 12), [a, b], 0.5, [y + 9.6, y + 10.1]);
        if !part {
            s.light(DARK, point(mid, y + 13.), out, [1.7, 3.6], true);
            s.light(DARK, point(mid, y + 5.), out, [0.8, 2.2], true);
            s.light(
                DARK,
                point(0.5 * (p + q) - 0.03 * out, y + 11.6),
                -out,
                [1.3, 2.8],
                true,
            );
        }
        let t = rim(r + 1.4, 0., i);
        let line: Vec<Vec2> = (0..8).map(|k| t + rim(4.05, 0.5, k)).collect();
        s.polygon(
            tone(c, -6),
            &line,
            0.,
            if part { top - 2.4 } else { hi + 0.9 },
        );
        if !part {
            for h in [6., 11., 16.] {
                s.light(
                    DARK,
                    point(t + 3.78 * t.normalize(), y + h),
                    t.normalize(),
                    [0.35, 1.5],
                    true,
                );
            }
        }
    }
    s.polygon(
        [186, 172, 140],
        &(0..8).map(|i| rim(10., 0., i)).collect::<Vec<_>>(),
        0.,
        y,
    );
    // The door looks east, and it's pink. It's got a pointy hat, like a temple that's been squashed on.
    let out = rim(1., 0.5, 7);
    let mid = 0.5 * (rim(r, 0., 7) + rim(r, 0., 8));
    if !part {
        s.placed(mid, -out.y.atan2(out.x), |s| {
            let pink: Colour = [206, 142, 122];
            s.block(pink, [0.2, 0., 0.9, 6.4], y - 0.2, y + 7.4);
            s.gable(pink, [0.3, 0., 0.9, 6.8], y + 7.4, 2.);
            s.light(DARK, Vec3::new(0.68, y, 0.), Vec2::X, [2.4, 5.2], true);
        });
    }
    let stand = mid + 9. * out;
    match phase {
        "building" => {
            for i in 0..8 {
                let v = rim(r + 7.4, 0.5, i);
                s.rod(OAK, point(v, y - 1.), point(v, y + 15.), 0.14);
                s.rod(OAK, point(v, y + 9.), point(0.85 * v, y + 9.), 0.1);
            }
            folk(
                s,
                &[
                    (stand.x, stand.y),
                    (stand.x + 1.2, stand.y),
                    (4., 3.),
                    (-3., 4.),
                    (stand.x + 3., stand.y + 2.),
                ],
                y,
            );
        }
        "falcon" => {
            // He wrote a book about birds, that's mostly right. There's one on his glove. It's got a hat on as well.
            folk(
                s,
                &[
                    (stand.x, stand.y),
                    (stand.x + 1.6, stand.y + 0.6),
                    (stand.x - 0.6, stand.y + 2.),
                ],
                y,
            );
            for k in 0..3 {
                let p = stand + Vec2::from_angle(2. * k as f32) * (6. + 4. * k as f32);
                let h = y + 12. + 5. * k as f32;
                s.beam(
                    [102, 78, 58],
                    point(p, h),
                    point(p + Vec2::new(0.9, 0.7), h + 0.3),
                    0.1,
                );
                s.beam(
                    [102, 78, 58],
                    point(p, h),
                    point(p + Vec2::new(-0.9, 0.7), h + 0.3),
                    0.1,
                );
            }
        }
        "sheep" => {
            for i in 0..16 {
                let p = stand + Vec2::new(-7. + 16. * odd(i), -6. + 13. * odd(i + 30));
                let lo = high(p);
                s.boulder([226, 220, 204], p, lo + 0.55, 0.42);
                s.boulder([92, 82, 72], p + 0.45 * Vec2::X, lo + 0.7, 0.17);
            }
            folk(s, &[(stand.x + 3., stand.y - 5.)], y - 0.3);
        }
        _ => folk(
            s,
            &[
                (stand.x, stand.y),
                (stand.x + 1., stand.y + 1.),
                (stand.x + 4., stand.y - 1.),
                (2., 3.),
                (-3., -2.),
            ],
            y,
        ),
    }
    for i in 0..24 {
        let v = Vec2::from_angle(TAU * i as f32 / 24.) * (50. + 12. * odd(i));
        if phase == "now" && (v - 1.6 * stand).length() > 16. {
            s.boulder([72, 106, 62], v, high(v) + 2.6, 2.2 + odd(i));
            s.post(
                [98, 78, 58],
                v,
                &[(0.2, high(v) - 0.5), (0.2, high(v) + 1.6)],
                5,
            );
        }
    }
}

/// One trullo: a square room with a cone on, and a stone ball or something on that.
fn trullo(s: &mut Site, p: Vec2, half: f32, wall: f32, sign: usize) {
    let roof: Colour = [142, 138, 130];
    s.block(WHITE, [p.x, p.y, 2. * half, 2. * half], 0., wall);
    let r = 1.08 * half;
    let rise = 1.9 * half;
    let n = s.steps(18, 12, 7);
    let k = s.steps(9, 5, 2);
    let line: Vec<(f32, f32)> = (0..k)
        .flat_map(|i| {
            let [a, b] = [i, i + 1].map(|i| i as f32 / k as f32);
            let at = |t: f32| r * (1. - t).powf(0.86);
            [(at(a), wall + rise * a), (at(b) + 0.06, wall + rise * b)]
        })
        .collect();
    s.post(roof, p, &line, n);
    let top = wall + rise;
    s.post(
        WHITE,
        p,
        &[
            (0.34, top - 0.4),
            (0.2, top + 0.1),
            (0.3, top + 0.3),
            (0., top + 0.8),
        ],
        8,
    );
    if s.near() && sign > 0 {
        // They've painted something on it, for luck, or for God, or because of the photographs.
        let h = wall + 0.42 * rise;
        let out = Vec2::Y;
        let q = p + (r * 0.58_f32.powf(0.86) + 0.12) * out;
        if sign == 1 {
            s.block(WHITE, [q.x, q.y, 0.14, 0.2], h - 0.5, h + 0.6);
            s.block(WHITE, [q.x, q.y, 0.7, 0.2], h + 0.1, h + 0.25);
        } else {
            s.medal(WHITE, point(q + 0.05 * out, h), out, 0.4);
        }
    }
}

/// Alberobello: houses made of stones with nothing holding them, for taking down quickly.
pub(super) fn trulli(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.66;
    s.block([204, 196, 178], [0., 0., 72., 60.], 0., 0.63);
    let down = phase == "tax";
    for row in 0..4 {
        for i in 0..8 {
            let seed = row * 8 + i;
            let p = Vec2::new(
                -30. + 8.4 * i as f32 + 1.4 * odd(seed),
                -23. + 14. * row as f32 + if i % 2 == 0 { 0. } else { 1.6 },
            );
            if (row == 1 || row == 2) && (3..5).contains(&i)
                || phase == "first" && !seed.is_multiple_of(3)
            {
                continue;
            }
            let half = 2.3 + 0.7 * odd(seed + 3);
            if down && odd(seed + 11) < 0.62 {
                // Somebody's coming from Naples to count the houses. What houses?
                for k in 0..s.steps(22, 12, 5) {
                    let v = Vec2::from_angle(2.4 * k as f32) * half * 0.24 * (k as f32).sqrt();
                    s.boulder(
                        tone([176, 170, 156], (24. * odd(k)) as i32 - 12),
                        p + v,
                        y + 0.9 * (1. - v.length() / (1.3 * half)).max(0.),
                        0.45,
                    );
                }
                continue;
            }
            trullo(s, p, half, 2.4, if phase == "now" { seed % 3 } else { 0 });
            s.light(
                OAK,
                point(p + (half + 0.02) * Vec2::Y, y),
                Vec2::Y,
                [1., 1.9],
                true,
            );
            if seed.is_multiple_of(2) {
                trullo(s, p + Vec2::new(0.6, -4.3), 1.7, 2.2, 0);
            }
            if phase == "now" && s.near() {
                for dx in [-1.4, 1.4] {
                    s.boulder([192, 72, 82], p + Vec2::new(dx, half + 0.4), y + 0.5, 0.26);
                    s.block(
                        [176, 102, 72],
                        [p.x + dx, p.y + half + 0.4, 0.4, 0.4],
                        0.4,
                        y + 0.4,
                    );
                }
            }
        }
    }
    // The Sovereign. It's got an upstairs, so everybody had to have a look at the stairs.
    if phase != "first" {
        let p = Vec2::new(1.4, -2.6);
        s.block(WHITE, [p.x, p.y, 13., 11.], 0., 3.4);
        s.block(WHITE, [p.x, p.y, 7.4, 7.4], 3.4, 7.);
        for (dx, dz, half) in [
            (-4.4, 3.2, 2.),
            (4.4, 3.2, 2.),
            (-4.4, -3.2, 2.),
            (4.4, -3.2, 2.),
        ] {
            trullo(s, p + Vec2::new(dx, dz), half, 3.5, 0);
        }
        trullo(s, p, 3.8, 7., if phase == "now" { 1 } else { 0 });
        s.block(WHITE, [p.x, p.y + 5.6, 4.2, 0.7], 0., 5.4);
        s.gable(WHITE, [p.x + 0., p.y + 5.6, 0.5, 0.5], 5.4, 0.4);
        s.light(OAK, point(p + 5.97 * Vec2::Y, y), Vec2::Y, [1.5, 2.6], true);
        s.square_pane(DARK, point(p + 5.97 * Vec2::Y, 3.7), Vec2::Y, [0.7, 0.9]);
    }
    let crowd: &[(f32, f32)] = match phase {
        "first" => &[(2., 4.), (3., 5.)],
        "tax" => &[
            (0., 6.),
            (1.4, 6.6),
            (3., 7.),
            (-6., 5.),
            (-16., -2.),
            (20., 4.),
            (22., 5.),
        ],
        _ => &[
            (0., 6.),
            (1.2, 7.),
            (-8., 7.),
            (-9., 6.4),
            (12., 8.),
            (24., -9.),
            (-22., 13.),
            (6., 21.),
        ],
    };
    folk(s, crowd, y);
    for i in 0..7 {
        tree(
            s,
            Vec2::new(-33. + 11. * i as f32, 28.),
            4.6 + 1.6 * odd(i),
            i,
        );
    }
}
