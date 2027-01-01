//! Mosques made of mud. Every year everybody pats some more on.
use super::*;

const LIME: Colour = [238, 232, 218];

fn sandy(p: Vec2) -> Colour {
    mix([222, 176, 128], [202, 152, 106], 0.5 + 0.8 * slow(p, 0.07))
}

/// Larabanga. It's a very small mosque with a lot of elbows. Mecca's at `+z`.
pub(super) fn larabanga(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let high = |p: Vec2| LOW + 0.8 + 0.3 * slow(p, 0.06);
    ground(s, [74., 66.], [60, 54], high, |p, _, _| {
        mix(
            sandy(p),
            [142, 152, 84],
            ease(34., 60., p.length()) - 0.3 * slow(p, 0.09),
        )
    });
    let y = high(Vec2::ZERO);
    let (c, h) = (LIME, 3.4);
    s.block(c, [0., 0., 8., 8.], y - 0.8, y + h);
    s.block(tone(c, -40), [0., 0., 7., 7.], y + h - 0.1, y + h + 0.08);
    for d in [-1., 1.] {
        s.block(c, [0., 3.8 * d, 8., 0.4], y + h - 0.1, y + h + 0.5);
        s.block(c, [3.8 * d, 0., 0.4, 8.], y + h - 0.1, y + h + 0.5);
    }
    // Twelve of these, for leaning on. The mosque's leaning on them, not you.
    for k in 0..12 {
        let t = -3.9 + 3.9 * (k % 3) as f32;
        let p = match k / 3 {
            0 => Vec2::new(t, 4.3),
            1 => Vec2::new(t, -4.3),
            2 => Vec2::new(4.3, 0.92 * t - 0.2),
            _ => Vec2::new(-4.3, 0.92 * t - 0.2),
        };
        s.post(
            c,
            p,
            &[
                (0.95, y - 0.6),
                (0.7, y + 2.4),
                (0.34, y + h + 0.9),
                (0., y + h + 1.5),
            ],
            9,
        );
        if s.near() && phase != "new" {
            let out = Vec2::new((p.x / 4.2).trunc(), (p.y / 4.2).trunc());
            let side = out.perp() * 0.9;
            for v in [1.5, 2.5] {
                let q = p + out * 0.3;
                let [a, b] = [q - side, q + side].map(|q| Vec3::new(q.x, y + v, q.y));
                s.rod([62, 48, 40], a, b, 0.1);
            }
        }
    }
    let (mihrab, minaret) = (Vec2::new(0., 4.2), Vec2::new(3.4, 3.4));
    if phase == "storm" {
        for (p, n) in [(mihrab, 11), (minaret, 9)] {
            s.post(
                tone(MUD, 10),
                p,
                &[(2., y - 0.3), (1.2, y + 1.4), (0., y + 1.9)],
                9,
            );
            for i in 0..n {
                let q =
                    p + Vec2::from_angle(2.4 * i as f32) * (1.2 + 1.8 * odd(i)) + Vec2::new(0., 1.);
                s.boulder([MUD, LIME][i % 2], q, y - 0.15, 0.3 + 0.3 * odd(i + 4));
            }
            s.rod(
                OAK,
                Vec3::new(p.x - 1.4, y + 0.4, p.y + 2.),
                Vec3::new(p.x + 1.3, y + 1.7, p.y + 0.6),
                0.08,
            );
        }
        folk(
            s,
            &[(-4., 10.), (-2., 11.), (1., 11.), (5., 9.), (7., 11.)],
            y,
        );
    } else {
        spike(s, c, mihrab, y, [3., 0.9, 5.3], 3);
        spike(s, c, minaret, y, [3., 0.9, 6.2], 4);
    }
    s.patch(
        DARK,
        Vec3::new(4.06, y, -2.),
        Vec2::X,
        [-0.45, 0.45],
        [0., 1.5],
    );
    // He had a sleep by this stone, and when he woke up somebody had started the walls.
    for (i, (x, z)) in [(-13., 9.), (-12., 10.2), (-14.2, 10.), (-13., 10.)]
        .into_iter()
        .enumerate()
    {
        s.boulder(
            [142, 126, 112],
            Vec2::new(x, z),
            y - 0.2 + 0.5 * (i / 3) as f32,
            0.7,
        );
    }
    baobab(s, Vec3::new(-13., y - 0.3, -9.), 13., 1.7, true);
    for i in 0..14 {
        let a = 0.5 + 0.42 * i as f32;
        let p = Vec2::from_angle(a) * (30. + 14. * odd(i));
        if p.y > 14. && p.x.abs() < 20. {
            continue;
        }
        if i % 3 == 0 {
            hut(s, p, high(p), 2.4);
        } else {
            mudhouse(
                s,
                tone(MUD, (i % 5) as i32 * 5 - 10),
                [p.x, p.y, 7.4, 5.],
                high(p),
                2.7,
            );
        }
    }
    if phase != "storm" {
        for i in 0..6 {
            folk(s, &[(8. + 2. * odd(i), -5. + 2. * i as f32)], y);
        }
    }
    for i in 0..12 {
        let p = Vec2::from_angle(2.4 * i as f32) * (52. + 9. * odd(i));
        if p.y < 30. {
            bush(s, p, high(p), 7. + 2. * odd(i + 4), i);
        }
    }
}

/// The big mosque at Niono. Mecca's at `+z`, and the tall tower's round the back, over the front door.
pub(super) fn niono(s: &mut Site) {
    let small = s.phase == Some("small");
    let high = |p: Vec2| LOW + 0.7 + 0.14 * slow(p, 0.07);
    ground(s, [96., 88.], [56, 52], high, |p, _, _| sandy(p));
    let y = LOW + 0.7;
    let c: Colour = [206, 156, 112];
    let (l, w, h) = if small {
        (22., 13., 6.)
    } else {
        (38., 17.4, 8.)
    };
    let back = 12. - w;
    s.block(
        tone(c, -18),
        [0., 12. - 0.5 * w, l, w],
        y - 0.8,
        y + h - 0.5,
    );
    for (a, b, n) in [
        ((-0.5 * l, 12.), (0.5 * l, 12.), if small { 9 } else { 15 }),
        (
            (-0.5 * l, back),
            (0.5 * l, back),
            if small { 9 } else { 15 },
        ),
        ((-0.5 * l, back), (-0.5 * l, 12.), if small { 5 } else { 7 }),
        ((0.5 * l, back), (0.5 * l, 12.), if small { 5 } else { 7 }),
    ] {
        ribbed(s, c, [a.into(), b.into()], [y, h], n);
    }
    let towers: &[(f32, f32, f32)] = if small {
        &[(0., 12.6, 11.)]
    } else {
        // One big one in the middle, and one each side to keep it company.
        &[(0., 12.8, 15.), (-11., 12.6, 12.4), (11., 12.6, 12.4)]
    };
    for &(x, z, t) in towers {
        spike(s, tone(c, 6), Vec2::new(x, z), y, [5., 2.6, t], 6);
    }
    if small {
        folk(s, &[(-14., 20.), (-12., 22.), (13., 20.), (4., 24.)], y);
        for i in 0..9 {
            let p = Vec2::new(17. + 1.6 * (i % 3) as f32, 2. + 2.4 * (i / 3) as f32);
            // Bricks, having a lie down in the sun.
            s.block(tone(c, -8), [p.x, p.y, 1.2, 1.8], y - 0.1, y + 0.66);
        }
    } else {
        // The yard, and the ladies' house with an upstairs, and the door with the tallest tower on.
        let z0 = -27.;
        for (a, b, n) in [
            ((-19., z0), (19., z0), 13),
            ((-19., z0), (-19., back), 8),
            ((19., z0), (19., back), 8),
        ] {
            ribbed(s, c, [a.into(), b.into()], [y, 4.6], n);
        }
        mudhouse(s, c, [-13., -15., 10., 15.], y, 6.6);
        s.block(c, [13., -16., 7., 9.], y - 0.8, y + 4.);
        spike(s, tone(c, 6), Vec2::new(0., z0), y, [7., 3.2, 18.5], 8);
        s.light(
            DARK,
            Vec3::new(0., y, z0 - 3.5),
            Vec2::NEG_Y,
            [2., 3.6],
            true,
        );
        for i in 0..18 {
            let p = Vec2::new(-8. + 2. * (i % 9) as f32, -10. - 3. * (i / 9) as f32);
            folk(s, &[(p.x, p.y)], y);
        }
        folk(s, &[(-16., 22.), (-4., 20.), (-2., 21.), (14., 24.)], y);
    }
    for x in [-7_f32, 7., -15., 15.] {
        if x.abs() < 0.5 * l {
            s.light(DARK, Vec3::new(x + 1.3, y, 12.46), Vec2::Y, [1., 2.2], true);
        }
    }
    for i in 0..if small { 12 } else { 34 } {
        // The canals made it a town. Before that it was a field, and before that it was a bit of desert.
        let (row, k) = (i % 2, i / 2);
        let x = -78. + 9.6 * k as f32;
        let z = [38., -46.][row] + 7. * odd(i) * [1., -1.][row];
        mudhouse(
            s,
            tone(MUD, (i % 7) as i32 * 4 - 12),
            [x, z, 8., 6.],
            y,
            2.8 + 0.4 * odd(i),
        );
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(86., 78.) * (0.6 + 0.3 * odd(i));
        if p.x.abs() > 30. || p.y.abs() > 62. {
            s.tree(p, high(p) - 0.3, 6. + 3. * odd(i + 3));
        }
    }
}

/// Hamdullahi: the mosque and the palace, in the middle of an enormous square town that isn't there.
pub(super) fn hamdullahi(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let city = phase == "new";
    let high = |p: Vec2| LOW + 0.8 + if city { 0.1 } else { 0.5 } * slow(p, 0.09);
    ground(s, [116., 102.], [84, 74], high, |p, _, _| {
        if city {
            sandy(p)
        } else {
            mix([216, 156, 106], [176, 156, 96], 0.5 + 0.9 * slow(p, 0.08))
        }
    });
    let y = LOW + 0.8;
    // The palace. His wall's stone, because a wall that's mud wants patting, and he was busy.
    let stone: Colour = [172, 142, 118];
    let (x0, z0, x1, z1) = (-44., -58., 40., -8.);
    for (i, (a, b)) in [
        ((x0, z1), (-7., z1)),
        ((-3., z1), (x1, z1)),
        ((x1, z1), (x1, z0)),
        ((x1, z0), (x0, z0)),
        ((x0, z0), (x0, z1)),
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = ((b - a).length() / 6.).ceil() as usize;
        for k in 0..n {
            let [p, q] = [k, k + 1].map(|k| a.lerp(b, k as f32 / n as f32));
            let h = if city {
                4.6
            } else {
                0.9 + 1.3 * odd(k + 9 * i)
            };
            s.walling(
                tone(stone, (k % 3) as i32 * 6 - 6),
                [p, q],
                1.1,
                [y - 0.8, y + h],
            );
        }
    }
    if city {
        for (x, z) in [(x0, z1), (x1, z1), (x1, z0), (x0, z0)] {
            s.post(stone, Vec2::new(x, z), &[(3.4, y - 0.8), (3., y + 6.2)], 12);
        }
        for (x, z, l, w, h) in [
            (-24., -46., 26., 8., 5.4),
            (18., -48., 24., 7., 4.2),
            (-36., -28., 7., 16., 3.6),
            (30., -28., 7., 18., 3.6),
            (0., -34., 15., 10., 6.6),
        ] {
            mudhouse(s, MUD, [x, z, l, w], y, h);
        }
        quarters(s, y);
    }
    let shape = [0., 15., 38., 17.];
    match phase {
        "new" => {
            mudhouse(s, tone(MUD, 8), shape, y, 5.);
            s.taper(
                tone(MUD, 12),
                [0., 24., 3.4, 2.4],
                y - 0.6,
                y + 6.4,
                [1.6, 1.4],
            );
            for i in 0..24 {
                let p = Vec2::new(-26. + 6.6 * (i % 8) as f32, 29. + 2.6 * (i / 8) as f32);
                folk(s, &[(p.x, p.y)], y);
            }
        }
        "gone" => {
            s.rooms_left(tone(MUD, 4), shape, [6, 2], 0.9, [y - 0.5, 1.7]);
            for i in 0..14 {
                let p = Vec2::new(-90. + 180. * odd(i), 34. + 40. * odd(i + 20));
                cow(s, p, 6. * odd(i + 8), high(p), i);
            }
        }
        _ => again(s, shape, y),
    }
    if !city {
        for i in 0..26 {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(106., 92.) * (0.5 + 0.44 * odd(i));
            if (p.y < 30. || p.x.abs() > 40.) && ((p.x + 2.).abs() > 30. || p.y.abs() > 40.) {
                thorn(s, p, high(p), 4. + 2. * odd(i + 5));
            }
        }
        for i in 0..s.steps(26, 18, 0) {
            let p = Vec2::new(-96. + 192. * odd(i + 3), -92. + 180. * odd(i + 33));
            if p.length() < 96. && !(p.x.abs() < 50. && p.y > -64. && p.y < 40.) {
                s.broken(
                    tone(MUD, 4),
                    [p.x, p.y, 7. + 4. * odd(i), 1.],
                    high(p) - 0.3,
                    0.9,
                );
            }
        }
    }
}

/// The new one. It's on the old one's feet.
fn again(s: &mut Site, shape: [f32; 4], y: f32) {
    let c: Colour = [212, 166, 122];
    let [x, z, l, w] = shape;
    s.block(tone(c, -18), shape, y - 0.8, y + 5.);
    for (a, b, n) in [
        ((-0.5 * l, z + 0.5 * w), (0.5 * l, z + 0.5 * w), 13),
        ((-0.5 * l, z - 0.5 * w), (0.5 * l, z - 0.5 * w), 13),
        ((-0.5 * l, z - 0.5 * w), (-0.5 * l, z + 0.5 * w), 6),
        ((0.5 * l, z - 0.5 * w), (0.5 * l, z + 0.5 * w), 6),
    ] {
        ribbed(s, c, [a.into(), b.into()], [y, 5.4], n);
    }
    spike(
        s,
        tone(c, 6),
        Vec2::new(x, z + 0.5 * w),
        y,
        [4.4, 2.4, 10.4],
        5,
    );
    for d in [-1., 1.] {
        s.light(
            DARK,
            Vec3::new(8. * d, y, z + 0.5 * w + 0.5),
            Vec2::Y,
            [1.2, 2.6],
            true,
        );
    }
    // Two graves with a little roof on. That's him, and that's his friend.
    for x in [-9., -4.] {
        s.block(WHITE, [x, -22., 3.4, 5.], y - 0.4, y + 1.9);
    }
    for i in 0..9 {
        folk(s, &[(-16. + 4. * i as f32, 29. + 3. * odd(i))], y);
    }
}

/// Everybody else's houses, in rows.
fn quarters(s: &mut Site, y: f32) {
    for i in 0..s.steps(64, 46, 20) {
        // Sixty streets, and a school in every one of them. There wasn't any getting out of it.
        let (a, b) = (i % 8, i / 8);
        let p = Vec2::new(
            -92. + 26.4 * a as f32,
            [-90., -76., 52., 66., 80., -62., 40., 92.][b],
        );
        if p.length() > 104. || b == 5 && p.x.abs() < 52. || b == 6 && p.x.abs() < 30. {
            continue;
        }
        mudhouse(
            s,
            tone(MUD, (i % 7) as i32 * 4 - 12),
            [p.x + 3. * odd(i), p.y, 12., 7.],
            y,
            2.8,
        );
    }
}
