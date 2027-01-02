//! Up the hill, where it smells nice. Except for the bats.
use super::*;

/// A hillside: up at the back, `-z`, and down at the front.
fn slope(rise: f32) -> impl Fn(Vec2) -> f32 + Copy {
    move |p: Vec2| LOW + 0.8 + rise * ease(70., -96., p.y) + 0.8 * slow(p, 0.05)
}

/// Livingstone's bats. They're as wide as a door, and they hang up in the daytime like washing.
pub(super) fn bats(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let high = slope(38.);
    let cut = move |p: Vec2| now && p.y > 30. && p.x < 30.;
    ground(s, half, [112, 100], high, |p, _, _| {
        if cut(p) {
            return mix([166, 122, 82], [132, 142, 76], 0.5 + 0.9 * slow(p, 0.07));
        }
        mix([82, 104, 58], [104, 122, 70], 0.5 + 0.8 * slow(p, 0.05))
    });
    let roost = |p: Vec2| p.distance(Vec2::new(0., -8.)) < 17.;
    wood(s, half, 230, 22., high, move |p| roost(p) || cut(p));
    // The tree they like. You can tell, they've eaten all its leaves off.
    let p = Vec2::new(0., -14.);
    let y = high(p);
    let bark: Colour = [156, 142, 124];
    s.post(
        bark,
        p,
        &[
            (2.3, y - 0.8),
            (1.2, y + 2.2),
            (0.9, y + 19.),
            (0.4, y + 30.),
        ],
        9,
    );
    for k in 0..11 {
        let v = Vec2::from_angle(2.4 * k as f32);
        let up = y + 12. + 1.5 * k as f32;
        let l = 11. - 0.5 * k as f32;
        let (a, b) = (p + 0.4 * v, p + l * v);
        s.rod(
            bark,
            Vec3::new(a.x, up, a.y),
            Vec3::new(b.x, up + 2., b.y),
            0.26,
        );
        s.boulder(tone([92, 122, 64], (k % 3) * 9 - 9), b, up + 1.4, 1.5);
        for j in 0..s.steps(6, 4, 0) {
            let t = 0.28 + 0.12 * j as f32;
            let q = a + t * (b - a);
            let top = up + 2. * t - 0.2;
            let fur: Colour = if (k as usize + j).is_multiple_of(3) {
                [152, 96, 56]
            } else {
                [58, 50, 48]
            };
            s.taper(fur, [q.x, q.y, 0.3, 0.3], top - 1.1, top, [0.7, 0.6]);
        }
    }
    // And these ones are up. One and a half metres, tip to tip!
    for i in 0..s.steps(16, 9, 0) {
        let q = p + Vec2::from_angle(2.4 * i as f32) * (12. + 20. * odd(i));
        let up = y + 26. + 9. * odd(i + 30);
        s.placed(q, TAU * odd(i + 5), |s| {
            s.block([66, 54, 50], [0., 0., 0.5, 0.3], up - 0.1, up + 0.2);
            for z in [-1., 1.] {
                s.beam(
                    [52, 44, 44],
                    Vec3::new(0., up + 0.1, 0.1 * z),
                    Vec3::new(-0.15, up + 0.45, 0.85 * z),
                    0.34,
                );
            }
        });
    }
    let q = Vec2::new(12., 12.);
    folk(s, &[(q.x, q.y), (q.x + 1.7, q.y + 0.4)], high(q));
    if now {
        for i in 0..15 {
            let q = Vec2::new(-62. + 15. * (i % 5) as f32, 46. + 11. * (i / 5) as f32);
            let y = high(q);
            // Bananas.
            s.post([142, 152, 92], q, &[(0.24, y - 0.3), (0.2, y + 2.2)], 5);
            for k in 0..s.steps(6, 4, 3) {
                let v = Vec2::from_angle(1.05 * k as f32 + i as f32);
                s.beam(
                    [126, 162, 78],
                    Vec3::new(q.x, y + 2.2, q.y),
                    Vec3::new(q.x + 1.6 * v.x, y + 2.6, q.y + 1.6 * v.y),
                    0.5,
                );
            }
        }
    }
}

/// Where the perfume comes from. You boil a whole tree's worth of flowers all day and you get a cupful.
pub(super) fn still(s: &mut Site) {
    let old = s.phase == Some("old");
    let half = [110., 98.];
    let high = |p: Vec2| LOW + 1. + 2.4 * ease(30., -70., p.y) + 0.3 * slow(p, 0.05);
    let yard = |p: Vec2| p.x.abs() < 24. && p.y > 2. && p.y < 32.;
    ground(s, half, [84, 74], high, |p, _, _| {
        if yard(p) {
            return [176, 142, 112];
        }
        mix([142, 152, 84], [166, 132, 88], 0.4 + 0.7 * slow(p, 0.06))
    });
    let mut i = 0;
    for r in 0..9 {
        for c in 0..19 {
            let p = Vec2::new(-81. + 9. * c as f32, -70. + 8. * r as f32);
            i += 1;
            if (p / Vec2::from(half)).length() < 0.78 {
                ylang(s, p, high(p), i);
            }
        }
    }
    // The shed's got no walls, because of the heat. And the smell, I expect. It's a good smell but there's a lot of it.
    let y = high(Vec2::new(0., 15.));
    for x in [-9.4, 0., 9.4] {
        for z in [9.6, 20.4] {
            s.post(OAK, Vec2::new(x, z), &[(0.2, y - 0.5), (0.2, y + 4.3)], 6);
        }
    }
    let roof = if old { THATCH } else { TIN };
    s.ridged(roof, [0., 15., 22., 13.6], y + 4.2, 2.6);
    let copper: Colour = if old { [196, 116, 72] } else { [186, 188, 192] };
    for x in [-5., 4.] {
        let p = Vec2::new(x, 14.);
        s.block([126, 106, 96], [x, 14., 3.2, 3.2], y - 0.4, y + 1.1);
        s.block([246, 152, 62], [x, 15.62, 1., 0.1], y + 0.1, y + 0.8);
        s.post(
            copper,
            p,
            &[
                (1.1, y + 1.1),
                (1.2, y + 2.5),
                (0.5, y + 3.1),
                (0.24, y + 3.9),
            ],
            12,
        );
        s.rod(
            copper,
            Vec3::new(x, y + 3.8, 14.),
            Vec3::new(x + 3., y + 2., 14.),
            0.13,
        );
        s.post(
            [142, 156, 162],
            p + Vec2::X * 3.,
            &[(0.8, y), (0.8, y + 2.1)],
            10,
        );
    }
    for k in 0..14 {
        let p = Vec2::new(-17. + 1.5 * (k % 5) as f32, 24. + 1.3 * (k / 5) as f32);
        s.block([142, 106, 76], [p.x, p.y, 1.3, 0.34], y - 0.05, y + 0.3);
    }
    for (k, x) in [12., 14.4, 16.8].into_iter().enumerate() {
        let p = Vec2::new(x, 25. - 0.4 * k as f32);
        s.post([176, 142, 92], p, &[(0.5, y), (0.8, y + 0.7)], 9);
        s.boulder([242, 216, 86], p, y + 0.4, 0.72);
    }
    folk(
        s,
        &[
            (13., 27.),
            (15.6, 27.),
            (-2., 17.4),
            (-13., 21.),
            (-30., -20.),
            (22., -36.),
        ],
        y,
    );
    for k in 0..s.steps(20, 20, 9) {
        let p = Vec2::from_angle(0.314 * k as f32) * Vec2::new(86., 76.);
        palm(s, p, high(p), if k == 0 { 14. } else { 9. + 3. * odd(k) });
    }
}

/// Nyumbadju. A man came to collect orchids, and then he collected the trees, and then the island.
pub(super) fn nyumbadju(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 108.];
    let high = |p: Vec2| {
        LOW + 1. + 6. * ease(20., -80., p.y) + 0.4 * slow(p, 0.05) * ease(20., 40., p.length())
    };
    let clear = |p: Vec2| (p / Vec2::new(44., 34.)).length() < 1. || (p.x.abs() < 5. && p.y > 0.);
    ground(s, half, [92, 82], high, |p, _, _| {
        if clear(p) && !now {
            return mix(
                [186, 158, 122],
                [142, 156, 84],
                ease(0.3, 1., (p / 40.).length()),
            );
        }
        mix([92, 122, 62], [122, 136, 76], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = high(Vec2::new(0., 4.)) - 0.1;
    let wall: Colour = [212, 200, 178];
    if now {
        // The walls that are left. The wood's having it back.
        for (r, h) in [
            ([-14., 4., 1., 12.], 3.6),
            ([12., 4., 1., 12.], 4.4),
            ([-6., -2., 16., 1.], 2.6),
            ([4., 10., 9., 1.], 3.1),
        ] {
            s.broken(tone([156, 150, 134], (h * 3.) as i32 - 9), r, y - 0.6, h);
        }
        s.broken([146, 138, 124], [30., -6., 1.4, 14.], y - 0.6, 4.);
        s.broken([146, 138, 124], [24., -13., 12., 1.4], y - 0.6, 3.);
    } else {
        s.block(wall, [0., 4., 26., 12.], y - 0.8, y + 4.2);
        s.block([222, 210, 186], [0., 11.6, 28., 3.4], y - 0.4, y + 0.5);
        for i in 0..8 {
            let x = -12.6 + 3.6 * i as f32;
            s.post(
                WHITE,
                Vec2::new(x, 12.8),
                &[(0.16, y + 0.4), (0.16, y + 3.4)],
                6,
            );
        }
        s.ridged([172, 92, 72], [0., 5.4, 30., 17.4], y + 4., 3.2);
        for i in 0..5 {
            s.block(
                [86, 112, 92],
                [-9.6 + 4.8 * i as f32, 10.04, 1.3, 0.2],
                y + 0.5,
                y + 3.,
            );
        }
        // The factory. It's got a wheel and a chimney and it eats the wood.
        let q = Vec2::new(30., -8.);
        let z = high(q) - 0.2;
        s.block([176, 150, 122], [q.x, q.y, 12., 16.], z - 1., z + 4.);
        s.ridged(TIN, [q.x, q.y, 13., 17.], z + 3.9, 2.4);
        s.taper(
            [162, 96, 76],
            [q.x + 8., q.y - 3., 2., 2.],
            z - 1.,
            z + 13.,
            [1.2, 1.2],
        );
        for i in 0..18 {
            let (x, k) = (12. + 1.1 * (i % 6) as f32, (i / 6) as f32);
            s.block(
                [152, 112, 78],
                [x + 4., -22. + 1.1 * (i % 6) as f32, 7., 0.9],
                z + 0.9 * k,
                z + 0.9 * k + 0.8,
            );
        }
        // His orchids. They're in pots and they've all got a label. I'd have liked a label.
        for i in 0..s.steps(24, 12, 0) {
            let p = Vec2::new(-34. + 2.6 * (i % 8) as f32, 20. + 2.6 * (i / 8) as f32);
            let y = high(p);
            s.post([176, 106, 76], p, &[(0.24, y), (0.34, y + 0.5)], 7);
            s.boulder(
                [[236, 232, 236], [206, 132, 172], [236, 206, 92]][i % 3],
                p,
                y + 0.6,
                0.34,
            );
        }
    }
    wood(s, half, 190, 17., high, move |p| {
        if now {
            (p / Vec2::new(38., 22.)).length() < 1. || (p.x.abs() < 4. && p.y > 0.)
        } else {
            clear(p) || p.y > 50.
        }
    });
    for i in 0..if now { 5 } else { 0 } {
        let p = Vec2::new(-9. + 5. * i as f32, 2. + 5. * odd(i));
        bush(s, p, high(p), 6. + 3. * odd(i), i);
    }
    // And this was here before him. People remember whose it is.
    for i in 0..4 {
        let p = Vec2::new(-34. + 5. * i as f32, -14. - 2. * odd(i));
        let z = high(p);
        s.block(tone(LAVA, 26), [p.x, p.y, 2.6, 1.5], z - 0.5, z + 0.7);
        s.taper(
            tone(LAVA, 44),
            [p.x - 1.1, p.y, 0.4, 1.1],
            z + 0.6,
            z + 1.7,
            [0.3, 0.3],
        );
    }
    folk(
        s,
        &[(0., 17.), (1.8, 17.6), (-26., -10.)],
        high(Vec2::new(0., 17.)),
    );
}

/// Mbaé Trambwé's town. That's the square in the middle, and everybody who's important gets a step to sit on.
pub(super) fn trambwe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 98.];
    let high = |p: Vec2| LOW + 0.9 + 2. * ease(10., -76., p.y) + 0.2 * slow(p, 0.05);
    let square = |p: Vec2| (p.x / 17.).abs().max(((p.y - 14.) / 12.).abs());
    ground(s, half, [84, 74], high, |p, _, _| {
        if square(p) < 1. {
            return [206, 190, 162];
        }
        mix([152, 142, 94], [176, 146, 112], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = high(Vec2::new(0., 14.)) - 0.05;
    for (r, h) in [
        ([-17.4, 14., 1.2, 25.], 0.6),
        ([17.4, 14., 1.2, 25.], 0.6),
        ([-11., 26.4, 12., 1.2], 0.6),
        ([11., 26.4, 12., 1.2], 0.6),
    ] {
        s.block([216, 206, 186], r, y - 0.5, y + h);
    }
    // The door into the square. You have to have had a very big wedding.
    for x in [-3.4, 3.4] {
        s.block(WHITE, [x, 26.4, 1.8, 1.6], y - 0.5, y + 3.6);
    }
    s.block(WHITE, [0., 26.4, 9., 1.7], y + 3.5, y + 4.7);
    s.merlons(
        WHITE,
        [Vec2::new(-4.5, 26.4), Vec2::new(4.5, 26.4)],
        y + 4.6,
        1.4,
        [0.7, 0.7, 1.2],
    );
    let wall: Colour = [186, 174, 156];
    if now {
        for (r, h) in [
            ([-10., -9., 1.2, 16.], 4.4),
            ([10., -9., 1.2, 16.], 3.4),
            ([0., -17., 21., 1.2], 5.),
            ([-4., -1.4, 11., 1.2], 2.8),
        ] {
            s.broken(tone(wall, -18), r, y - 0.6, h);
        }
    } else {
        s.block(wall, [0., -9., 21., 15.], y - 0.6, y + 5.6);
        s.block(tone(wall, 12), [0., -1.3, 21.4, 0.5], y + 5.1, y + 6.1);
        s.block(tone(wall, 12), [0., -16.7, 21.4, 0.5], y + 5.1, y + 6.1);
        s.block([96, 70, 50], [0., -1.4, 2.2, 0.3], y, y + 3.2);
        for x in [-7., -3.8, 3.8, 7.] {
            s.light(
                DARK,
                Vec3::new(x, y + 2.6, -1.44),
                Vec2::Y,
                [0.9, 1.6],
                true,
            );
        }
        let t = Vec2::new(-13., -14.);
        s.block(tone(wall, -8), [t.x, t.y, 6., 6.], y - 0.6, y + 8.4);
        for z in [-2.7, 2.7] {
            let side = [t + Vec2::new(-3., z), t + Vec2::new(3., z)];
            s.merlons(tone(wall, -8), side, y + 8.3, 1.6, [0.9, 0.9, 0.6]);
        }
    }
    for (i, x) in [24., 30., 36.].into_iter().enumerate() {
        let p = Vec2::new(x, -14. + 1.5 * i as f32);
        let z = high(p);
        s.block([222, 214, 196], [p.x, p.y, 4., 3.], z - 0.5, z + 1.5);
        for a in [-1.7, 1.7] {
            s.taper(
                WHITE,
                [p.x + a, p.y, 0.5, 2.6],
                z + 1.4,
                z + 2.9,
                [0.5, 0.5],
            );
        }
    }
    for i in 0..22 {
        let a = 0.2856 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(66., 58.) * (0.84 + 0.2 * odd(i)) + Vec2::Y * 4.;
        if p.y > 52. && p.x.abs() < 9. {
            continue;
        }
        if now {
            stone_house(s, p, 0.3 * odd(i), high(p), [7.6, 5.6, 2.9]);
        } else {
            let (q, z) = (p, high(p));
            s.block([176, 146, 102], [q.x, q.y, 6.4, 4.8], z - 0.5, z + 2.1);
            s.ridged(THATCH, [q.x, q.y, 7.8, 6.2], z + 2., 2.4);
        }
    }
    let ring: Vec<_> = (0..14)
        .map(|i| {
            if i % 2 == 0 {
                (-16., 5. + 1.4 * i as f32)
            } else {
                (16., 4. + 1.4 * i as f32)
            }
        })
        .collect();
    folk(s, &ring, y);
    folk(s, &[(0., 12.), (1.6, 13.), (26., -8.)], y);
    for i in 0..s.steps(20, 20, 9) {
        let p = Vec2::from_angle(0.314 * i as f32 + 0.1) * Vec2::new(84., 75.);
        palm(s, p, high(p), if i == 0 { 15. } else { 8. + 3. * odd(i) });
    }
    for i in 0..3 {
        let p = Vec2::new(-34. + 6. * i as f32, 36.);
        cow(s, p, 1. + i as f32, high(p), i);
    }
}
