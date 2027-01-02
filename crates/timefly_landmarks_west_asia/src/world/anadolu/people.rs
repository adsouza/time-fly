//! Some very tall gravestones, a very kind man and a very rich one.
use super::*;

/// The gravestones at Ahlat. They're red, and some of them are three times as tall as the people under them. It's like a crowd that's stopped.
pub(super) fn ahlat(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 150.];
    flat(s, half, 3., |p| {
        mix([148, 152, 92], [186, 172, 116], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 3.;
    let red: Colour = [168, 112, 88];
    let tomb = Vec2::new(66., 30.);
    let n = s.steps(330, 200, 70);
    for i in 0..n {
        let (row, k) = (i % 15, i / 15);
        let p = Vec2::new(
            -104. + 7. * k as f32 + 3. * odd(i),
            -66. + 9.4 * row as f32 + 2.4 * odd(i + 40),
        );
        if !on(1.06 * p, half) || (p - tomb).length() < 22. || (p.y + 4.).abs() < 3.4 {
            continue;
        }
        let h = 1.5 + 2.7 * odd(i + 3) * odd(i + 11).sqrt() + if i % 17 == 0 { 0.8 } else { 0. };
        let lean = if now { 0.5 * (odd(i + 6) - 0.5) } else { 0. };
        let c = tone(red, (i as i32 * 7) % 31 - 15);
        if now && i % 9 == 4 {
            s.block(c, [p.x, p.y, 1.1, 2.9], y - 0.3, y + 0.62);
            continue;
        }
        s.placed(p, lean, |s| {
            s.block(c, [0., 0., 0.36, 0.94], y - 0.4, y + h);
            if s.near() {
                s.block(tone(c, 12), [0., 0., 0.48, 1.08], y + h - 0.26, y + h);
                s.block(tone(c, -18), [1.3, 0., 2.1, 0.8], y - 0.3, y + 0.56);
                s.patch(
                    tone(c, -34),
                    Vec3::new(0.24, y + 0.3 * h, 0.),
                    Vec2::X,
                    [-0.32, 0.32],
                    [0., 0.56 * h],
                );
            }
        });
    }
    // Emir Bayindir's tomb. It's a round house with its front left off and a ring of little fat pillars. So he can see who's come.
    let c: Colour = [182, 122, 92];
    let p = tomb;
    let m = s.steps(26, 18, 10);
    s.block(tone(c, -10), [p.x, p.y, 11., 11.], y - 1., y + 3.);
    s.post(tone(c, 3), p, &[(4.7, y + 2.9), (4.7, y + 5.)], m);
    for i in 0..11 {
        let a = 0.5 * PI + 0.45 * (i as f32 - 5.);
        let q = p + 4.2 * Vec2::from_angle(a);
        s.post(
            tone(c, 11),
            q,
            &[
                (0.42, y + 4.9),
                (0.3, y + 5.5),
                (0.3, y + 7.4),
                (0.5, y + 8.),
            ],
            s.steps(9, 6, 4),
        );
    }
    s.arc(
        tone(c, -4),
        p,
        [2.6, 2.],
        [0.5 * PI + 2.5, 0.5 * PI + 3.78],
        s.steps(8, 6, 4),
        [y + 4.9, y + 8.],
    );
    s.post(
        tone(c, -34),
        p,
        &[(2.9, y + 4.9), (2.9, y + 8.)],
        s.steps(12, 8, 6),
    );
    s.post(tone(c, 6), p, &[(4.9, y + 7.9), (4.9, y + 10.8)], m);
    s.post([232, 206, 172], p, &[(5., y + 9.), (5., y + 9.7)], m);
    s.post(tone(c, -7), p, &[(5.3, y + 10.7), (0., y + 17.4)], m);
    for (i, (x, z)) in [(-86., 44.), (-70., -60.), (28., -66.)]
        .into_iter()
        .enumerate()
    {
        let q = Vec2::new(x, z);
        if !on(1.05 * q, half) {
            continue;
        }
        s.block(tone(c, -8), [x, z, 8.4, 8.4], y - 1., y + 2.4);
        s.post(
            tone(c, 4 * i as i32 - 4),
            q,
            &[(3.9, y + 2.3), (3.8, y + 8.6)],
            m,
        );
        s.post(tone(c, -9), q, &[(4.3, y + 8.5), (0., y + 13.6)], m);
        s.light(
            SHADE,
            Vec3::new(x, y + 2.8, z + 3.9),
            Vec2::Y,
            [1.4, 2.8],
            true,
        );
    }
    s.block([206, 190, 158], [0., -4., 200., 3.6], y - 0.5, y + 0.6);
    for i in 0..s.steps(40, 30, 10) {
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.66 + 0.1 * odd(i));
        bush(s, q, y - 0.1, 4. + 4. * odd(i + 1), i);
    }
    bush(s, Vec2::new(96., 44.), y, 19., 2);
    for i in 0..16 {
        let q = Vec2::new(-20. + 50. * odd(i), 66. + 20. * odd(i + 8));
        beast(s, SHEEP, q, 6. * odd(i), y);
    }
    crowd(s, if now { 12 } else { 16 }, [24., -4., 90., 2.6], y + 0.6);
    crowd(s, 6, [66., 44., 12., 6.], y);
}

/// Haji Bektash's house. He said whatever you look for, look for it in yourself. I looked. It was mostly jam.
pub(super) fn bektas(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 135.];
    flat(s, half, 3., |p| {
        let yard = (p.x.abs() - 25.).max((p.y - 2.).abs() - 74.);
        mix(
            [216, 206, 184],
            mix([126, 148, 90], [184, 170, 120], 0.5 + 0.9 * slow(p, 0.06)),
            ease(0., 3., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [214, 190, 148];
    let lead: Colour = [142, 148, 154];
    // Three yards, one after another. By the third one you've gone quiet without anybody asking.
    for (i, z) in [76., 28., -22., -72.].into_iter().enumerate() {
        if i == 3 {
            s.block(tone(c, -4), [0., z, 50., 1.4], y - 1., y + 4.6);
            continue;
        }
        for k in [-1., 1.] {
            s.block(
                tone(c, 3 * i as i32 - 5),
                [14. * k, z, 22., 1.6],
                y - 1.,
                y + 4.6,
            );
        }
        s.block(tone(c, 8), [0., z, 8., 4.4], y - 1., y + 8.);
        s.block(tone(c, 13), [0., z, 8.8, 5.2], y + 7.9, y + 8.5);
        for k in [-1., 1.] {
            s.light(
                SHADE,
                Vec3::new(0., y, z + 2.26 * k),
                Vec2::Y * k,
                [3.4, 5.2],
                true,
            );
        }
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, (4. * k) as i32),
            [25. * k, 2., 1.4, 148.],
            y - 1.,
            y + 4.6,
        );
    }
    // First yard: a wall with taps in. Three of them, for the three somethings.
    s.block(tone(c, 10), [-21., 52., 3., 12.], y - 1., y + 6.4);
    for i in 0..3 {
        let z = 48.4 + 3.6 * i as f32;
        s.light(
            tone(c, -38),
            Vec3::new(-19.44, y + 1.2, z),
            Vec2::X,
            [2.6, 3.8],
            true,
        );
        s.rod(
            [196, 226, 234],
            Vec3::new(-19.3, y + 2.2, z),
            Vec3::new(-18.5, y + 1.3, z),
            0.08,
        );
    }
    s.block([176, 168, 152], [-18.3, 52., 1.8, 11.6], y - 0.4, y + 1.2);
    s.block([92, 162, 176], [-18.3, 52., 1.2, 11.], y, y + 1.27);
    // Second yard: a pond, a stone lion who does the water, and the kitchen. The saucepan's got a name.
    s.block([196, 186, 168], [-4., 4., 15., 9.], y - 0.4, y + 1.);
    s.block([82, 156, 172], [-4., 4., 13.6, 7.6], y, y + 1.08);
    for k in [-1., 1.] {
        s.block(tone(c, 6), [20. * k, 2., 9., 42.], y - 1., y + 5.);
        for i in 0..6 {
            s.dome_on(lead, [20. * k, -15. + 6.8 * i as f32], y + 4.9, 3., 1.7);
        }
        arches(
            s,
            tone(c, -54),
            [Vec2::new(15.5 * k, -18.), Vec2::new(15.5 * k, 22.)],
            -Vec2::X * k,
            7,
            y + 0.3,
            [3.4, 4.],
        );
    }
    for i in 0..4 {
        s.block(
            tone(c, 9),
            [22., -12. + 8. * i as f32, 1.1, 1.1],
            y + 4.9,
            y + 9.4,
        );
        s.taper(
            lead,
            [22., -12. + 8. * i as f32, 1.5, 1.5],
            y + 9.3,
            y + 10.4,
            [0.1, 0.1],
        );
    }
    let lion = tone(MARBLE, -10);
    s.block(lion, [12.6, 12., 2., 1.], y + 1., y + 2.);
    s.boulder(lion, Vec2::new(11.4, 12.), y + 1.5, 0.72);
    s.block(tone(c, 3), [13., 12., 3.6, 2.6], y - 0.4, y + 1.05);
    s.rod(
        [196, 226, 234],
        Vec3::new(10.7, y + 1.9, 12.),
        Vec3::new(10., y + 0.6, 12.),
        0.08,
    );
    if now {
        // They were told to have a mosque, in 1834. So it's got one.
        s.block(tone(c, 5), [34., 4., 14., 15.], y - 1., y + 7.);
        s.dome_on(lead, [34., 4.], y + 6.9, 6., 4.4);
        let p = Vec2::new(29., -7.);
        let n = s.steps(12, 9, 6);
        s.post(tone(c, 9), p, &[(1.3, y - 1.), (1.05, y + 15.)], n);
        s.post(
            tone(c, 12),
            p,
            &[(1.05, y + 14.9), (1.8, y + 15.9), (1.8, y + 16.7)],
            n,
        );
        s.post(tone(c, 9), p, &[(0.9, y + 16.6), (0.88, y + 20.)], n);
        s.post(lead, p, &[(1.2, y + 19.9), (0., y + 24.)], n);
    }
    // Third yard: him. He's got a pointed roof, and roses, and a lot of friends with hats carved on their stones.
    let z = -52.;
    s.block(tone(c, 4), [-8., z, 26., 20.], y - 1., y + 7.);
    s.block(tone(c, 12), [-8., z, 27., 21.], y + 6.9, y + 7.6);
    s.post(
        tone(c, 7),
        Vec2::new(-12., z),
        &[(4.8, y + 7.5), (4.8, y + 10.2)],
        8,
    );
    s.post(
        lead,
        Vec2::new(-12., z),
        &[(5.4, y + 10.1), (0., y + 16.6)],
        8,
    );
    s.post(
        [222, 186, 92],
        Vec2::new(-12., z),
        &[(0.2, y + 16.3), (0., y + 18.)],
        5,
    );
    s.dome_on(lead, [0., z + 4.], y + 7.5, 3.8, 2.6);
    s.dome_on(lead, [0., z - 5.], y + 7.5, 3.4, 2.4);
    for i in 0..4 {
        s.post(
            MARBLE,
            Vec2::new(-16. + 5.4 * i as f32, z + 12.6),
            &[(0.34, y - 0.2), (0.3, y + 5.)],
            8,
        );
    }
    s.block(tone(c, 9), [-8., z + 11.6, 21., 4.6], y + 4.9, y + 5.7);
    s.light(
        [112, 76, 52],
        Vec3::new(-8., y, z + 10.06),
        Vec2::Y,
        [2., 3.6],
        true,
    );
    let b = Vec2::new(15., -56.);
    s.block(tone(c, 6), [b.x, b.y, 8., 8.], y - 1., y + 5.6);
    s.post(tone(c, 9), b, &[(3.8, y + 5.5), (3.8, y + 7.)], 8);
    s.post(lead, b, &[(4.4, y + 6.9), (0., y + 11.8)], 8);
    s.light(
        [112, 76, 52],
        Vec3::new(b.x, y, b.y + 4.06),
        Vec2::Y,
        [1.6, 2.9],
        true,
    );
    // And a mulberry tree so old that it's got crutches.
    let t = Vec2::new(12., -44.);
    bush(s, t, y, 8.6, 3);
    for k in 0..3 {
        let d = 2.3 * Vec2::from_angle(2.1 * k as f32);
        s.rod(
            [142, 112, 82],
            Vec3::new(t.x + 1.3 * d.x, y, t.y + 1.3 * d.y),
            Vec3::new(t.x + 0.8 * d.x, y + 4.4, t.y + 0.8 * d.y),
            0.14,
        );
    }
    for i in 0..26 {
        let q = Vec2::new(
            -20. + 3. * (i % 13) as f32,
            if i < 13 { -33. } else { -28. },
        );
        if q.x.abs() < 3. {
            continue;
        }
        s.block(
            tone(MARBLE, (i * 5) % 13 - 8),
            [q.x, q.y, 0.5, 0.26],
            y - 0.2,
            y + 1.2,
        );
        s.post(
            tone(MARBLE, 6),
            q,
            &[
                (0.2, y + 1.1),
                (0.34, y + 1.4),
                (0.3, y + 1.85),
                (0., y + 2.),
            ],
            7,
        );
    }
    for i in 0..22 {
        let q = Vec2::new(-18. + 36. * odd(i), 34. + 36. * odd(i + 6));
        if q.x > -14. && q.x.abs() > 4. {
            bush(s, q, y - 0.1, 3.4 + 3. * odd(i), i);
            s.boulder([226, 72, 96], q + Vec2::new(1.5, 1.), y + 0.1, 0.6);
        }
    }
    for i in 0..64 {
        let q =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.34 + 0.44 * i as f32 / 64.);
        if q.x.abs() > 48. && on(1.08 * q, half) {
            cottage(s, q, y, i);
        }
    }
    bush(s, Vec2::new(-38., 40.), y, 27., 1);
    crowd(s, 18, [2., 52., 26., 30.], y);
    crowd(s, if now { 16 } else { 12 }, [3., 15., 14., 9.], y);
    // They go round together, the men and the ladies, with their arms up, like birds who've just had good news.
    for i in 0..if s.near() { 8 } else { 0 } {
        let q = Vec2::new(4., -8.) + 4. * Vec2::from_angle(TAU * i as f32 / 8.);
        s.standing(
            [[196, 62, 62], [62, 122, 92], [236, 226, 206], [72, 92, 152]][i % 4],
            q,
            Vec2::new(4., -8.) - q,
            y,
            1.75,
        );
    }
}

/// The Cakiraga mansion, in Birgi. He had one wife from Istanbul and one from Izmir, and they were both homesick. So he painted them each a wall.
pub(super) fn birgi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [115., 105.];
    let high = |p: Vec2| {
        LOW + 5. + 13. * ease(-34., -88., p.y) - 3. * ease(40., 60., p.y)
            + 1.2 * slow(p, 0.06) * ease(34., 50., p.length())
    };
    ground(s, half, [90, 84], high, |p, _, _| {
        let garden = (p.x.abs() - 27.).max((p.y - 4.).abs() - 25.);
        mix(
            mix([112, 148, 82], [146, 160, 92], 0.5 + 0.9 * slow(p, 0.08)),
            [196, 182, 150],
            ease(0., 2., garden) * ease(0.3, 0.7, 0.5 + slow(p, 0.1)),
        )
    });
    let y = LOW + 5.;
    let stone: Colour = [196, 182, 158];
    let white: Colour = [242, 234, 216];
    let wood: Colour = [136, 92, 60];
    // It's a C. The bottom's stone and got horses in, and the top two are wood and got painting on, every bit, even the underneath of the roof.
    let wings = [[0., -8., 30., 8.], [-11., 3., 8., 14.], [11., 3., 8., 14.]];
    for (i, r) in wings.into_iter().enumerate() {
        let t = 2 * i as i32 - 2;
        s.block(tone(stone, 2 * t), r, y - 2., y + 4.);
        s.block(
            tone(white, t),
            [r[0], r[1], r[2] + 0.5, r[3] + 0.5],
            y + 3.9,
            y + 7.6,
        );
        s.block(
            tone(white, t - 3),
            [r[0], r[1], r[2] + 1.5, r[3] + 1.5],
            y + 7.5,
            y + 11.6,
        );
        for v in [3.9, 7.5, 11.1] {
            s.block(
                tone(wood, t),
                [r[0], r[1], r[2] + 1.9, r[3] + 1.9],
                y + v - 0.16,
                y + v + 0.24,
            );
        }
    }
    for (r, up) in [
        ([0., -8., 34., 12.], 0.),
        ([-11., 2., 12., 20.], 0.05),
        ([11., 2., 12., 20.], 0.1),
    ] {
        s.block(tone(wood, 10), r, y + 11.5 + up, y + 11.9 + up);
        if r[2] > r[3] {
            s.ridged(tone(TILE, -4), r, y + 11.9 + up, 2.8);
        } else {
            s.taper(tone(TILE, -8), r, y + 11.9 + up, y + 14.6 + up, [0.6, 9.]);
        }
    }
    // The wives' pictures. There's boats in Istanbul's and there's hills in Izmir's. And flowers on everything that held still.
    for k in [-1., 1.] {
        let x = 11. * k;
        for (v, h) in [(4.6, 2.4), (8.3, 2.5)] {
            let z = if v > 6. { 10.82 } else { 10.32 };
            panes(
                s,
                [92, 72, 62],
                [Vec2::new(x - 3.8, z), Vec2::new(x + 3.8, z)],
                Vec2::Y,
                4,
                y + v,
                [1., h],
            );
            let e = if v > 6. { 15.82 } else { 15.32 };
            panes(
                s,
                [92, 72, 62],
                [Vec2::new(e * k, -11.), Vec2::new(e * k, 9.)],
                Vec2::X * k,
                8,
                y + v,
                [1., h],
            );
        }
        for i in 0..if s.near() { 6 } else { 0 } {
            let u = x - 3.6 + 1.44 * i as f32;
            let ink: Colour = [[196, 82, 72], [72, 122, 152], [112, 142, 82]][i % 3];
            s.patch(
                ink,
                Vec3::new(u, y + 11.0 - 0.1, 10.84),
                Vec2::Y,
                [-0.34, 0.34],
                [0., 0.36],
            );
            s.patch(
                ink,
                Vec3::new(u, y + 7.05, 10.34),
                Vec2::Y,
                [-0.34, 0.34],
                [0., 0.36],
            );
        }
    }
    for v in [4.1, 7.7] {
        s.block(wood, [0., -3.1, 14., 2.4], y + v - 0.2, y + v + 0.14);
        s.block(
            tone(wood, 8),
            [0., -2., 14., 0.12],
            y + v + 0.1,
            y + v + 1.2,
        );
        for i in 0..5 {
            s.block(
                tone(wood, -6),
                [-6.4 + 3.2 * i as f32, -2., 0.3, 0.3],
                y + v,
                y + v + 3.7,
            );
        }
        arches(
            s,
            [96, 74, 62],
            [Vec2::new(-6.6, -3.96), Vec2::new(6.6, -3.96)],
            Vec2::Y,
            4,
            y + v + 0.3,
            [1.3, 2.5],
        );
    }
    arches(
        s,
        SHADE,
        [Vec2::new(-6.6, -4.), Vec2::new(6.6, -4.)],
        Vec2::Y,
        3,
        y,
        [2.8, 3.3],
    );
    s.block([122, 92, 70], [0., -1., 2.2, 5.], y - 0.5, y + 1.2);
    for i in 0..6 {
        s.block(
            tone(wood, 4),
            [-4.6 + 0.7 * i as f32, 0.6, 0.8, 1.8],
            y + 0.7 * i as f32 - 0.5,
            y + 0.7 + 0.68 * i as f32,
        );
    }
    // A wall round it, to keep the garden in.
    for (i, r) in [
        [0., -21., 54., 0.9],
        [-16., 30., 22., 0.9],
        [16., 30., 22., 0.9],
        [-27., 4.5, 0.9, 51.],
        [27., 4.5, 0.9, 51.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(stone, 4 * i as i32 - 9), r, y - 3., y + 2.9);
        s.block(
            tone(TILE, -6),
            [r[0], r[1], r[2] + 0.6, r[3] + 0.6],
            y + 2.8,
            y + 3.2,
        );
    }
    for k in [-1., 1.] {
        s.block(tone(stone, 8), [4.4 * k, 30., 1.6, 1.8], y - 2., y + 4.6);
    }
    s.block(tone(wood, 8), [0., 30., 11., 3.], y + 4.5, y + 5.1);
    s.post(
        [176, 166, 148],
        Vec2::new(-14., 20.),
        &[(2.4, y - 0.3), (2.4, y + 0.9)],
        s.steps(14, 10, 6),
    );
    s.post(
        [92, 162, 176],
        Vec2::new(-14., 20.),
        &[(2., y), (2., y + 0.98)],
        s.steps(14, 10, 6),
    );
    for i in 0..12 {
        let p = Vec2::new(-21. + 8.4 * (i % 6) as f32, if i < 6 { 17. } else { 25. });
        if p.x.abs() > 4. && (p - Vec2::new(-14., 20.)).length() > 4.6 {
            bush(s, p, y - 0.1, 3. + 2. * odd(i), i);
        }
    }
    for i in 0..66 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.36 + 0.42 * i as f32 / 66.);
        if p.x.abs() < 34. && p.y.abs() < 36. || !on(1.1 * p, half) {
            continue;
        }
        cottage(s, p, high(p), i);
    }
    // Poplars. They're very thin and they all lean when I go past. I think it's the wind, but I'm not ruling it out.
    for i in 0..s.steps(44, 30, 12) {
        let p = Vec2::from_angle(2.4 * i as f32 + 0.9) * Vec2::from(half) * (0.38 + 0.4 * odd(i));
        if p.x.abs() > 31. || p.y.abs() > 36. {
            let h = 9. + 6. * odd(i + 2);
            s.post(
                tone([96, 136, 72], (i as i32 * 7) % 19 - 9),
                p,
                &[
                    (0.4, high(p) - 0.3),
                    (1.2, high(p) + 0.35 * h),
                    (0., high(p) + h),
                ],
                6,
            );
        }
    }
    let t = Vec2::new(6., -84.);
    bush(s, t, high(t) - 0.2, 20., 1);
    for i in 0..if now { 0 } else { 3 } {
        beast(
            s,
            HORSE,
            Vec2::new(-4. + 5. * i as f32, 14.),
            0.8 * i as f32,
            y,
        );
    }
    crowd(s, if now { 18 } else { 12 }, [3., 20., 20., 14.], y);
}
