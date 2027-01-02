//! Big rooms, for a lot of people at once. And a door, and it's the saddest one there is.
use super::*;

const GREY: Colour = [176, 166, 152];

/// The House of the People. It's got forty little pointy hats, and they're chimneys, only for hot air. Mostly that's what was in there.
pub(super) fn people(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 84.];
    ground(
        s,
        half,
        [60, 54],
        |_| LOW + 0.7,
        |p, _, _| {
            let near = ease(44., 36., (p / Vec2::new(1.1, 1.)).length());
            mix(red(p, 0.5), [196, 176, 150], 0.7 * near)
        },
    );
    let y = LOW + 0.7;
    let c = if now { [166, 152, 136] } else { GREY };
    let oval = |r: f32, n: usize| -> Vec<Vec2> {
        (0..n)
            .map(|i| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(r, 0.8 * r))
            .collect()
    };
    s.polygon(tone(c, -12), &oval(28.5, 40), y - 0.8, y + 5.6);
    s.polygon(tone(c, 12), &oval(30., 40), y + 5.5, y + 7.1);
    s.polygon(tone(c, -6), &oval(21., 32), y + 7., y + 8.8);
    for (i, p) in oval(29., 40).into_iter().enumerate() {
        // Concrete fins all the way round. You could play a very good game of it.
        s.block(tone(c, 6), [p.x, p.y, 0.8, 0.8], y - 0.6, y + 5.6);
        if s.near() && i % 2 == 0 {
            s.block(DARK, [0.985 * p.x, 0.985 * p.y, 0.9, 0.9], y + 2.6, y + 4.4);
        }
    }
    let mut hats = vec![];
    for (r, n) in [(25.5, 18), (17.4, 12), (10.8, 7), (4., 3)] {
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            hats.push((
                Vec2::from_angle(a) * Vec2::new(r, 0.8 * r),
                if r > 21. { 7. } else { 8.7 },
            ));
        }
    }
    for &(p, lo) in &hats {
        s.taper(
            tone(c, 4),
            [p.x, p.y, 3.6, 3.6],
            y + lo,
            y + lo + 4.2,
            [0.9, 0.9],
        );
        if s.near() {
            for k in 0..3 {
                let t = k as f32;
                let w = 3.5 - 0.82 * t;
                s.block(
                    [86, 78, 72],
                    [p.x, p.y, w, w],
                    y + lo + 0.7 + 1.1 * t,
                    y + lo + 0.95 + 1.1 * t,
                );
            }
        }
    }
    // The front door's at `+z`, with a roof, and an elephant each side.
    s.block(tone(c, 14), [0., 26., 15., 10.], y + 4.3, y + 5.1);
    for x in [-6.6, -2.2, 2.2, 6.6] {
        s.block(c, [x, 30.2, 0.7, 0.7], y - 0.6, y + 4.4);
    }
    s.patch(DARK, Vec3::new(0., y, 23.4), Vec2::Y, [-4., 4.], [0., 3.4]);
    for d in [-1., 1.] {
        big_elephant(
            s,
            Vec2::new(15. * d, 32.),
            d,
            y,
            if now {
                [142, 126, 112]
            } else {
                [206, 198, 184]
            },
        );
    }
    let n = if now { 26 } else { 70 };
    for i in 0..n {
        let p = Vec2::new(-26. + 52. * odd(i), 42. + 22. * odd(i + 90));
        folk(s, &[(p.x, p.y)], y);
    }
    if !now {
        for i in 0..8 {
            let x = -28. + 8. * i as f32;
            s.rod(
                OAK,
                Vec3::new(x, y - 0.3, 38.),
                Vec3::new(x, y + 7., 38.),
                0.08,
            );
            // Black and white and red. That was the flag then.
            s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
                Vec3::new(x, y + 6.9, 38.),
                2.1,
                1.5,
                0.09,
                timefly_landmarks_kit::flags::Pattern::HorizontalStripes(vec![
                    ([42, 38, 38], 1),
                    ([236, 232, 222], 1),
                    ([186, 46, 42], 1),
                ]),
            ));
        }
    }
    for i in 0..s.steps(20, 20, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(78., 68.);
        if p.y < 50. {
            bush(s, p, y, 7. + 3. * odd(i), i);
        }
    }
}

/// An elephant that's made of concrete. It's always been about to say something.
fn big_elephant(s: &mut Site, p: Vec2, d: f32, y: f32, c: Colour) {
    s.placed(p, if d > 0. { PI } else { 0. }, |s| {
        s.block(tone(c, -20), [0., 0., 6.4, 3.4], y - 0.5, y + 0.9);
        for (x, z) in [(-1.6, -0.8), (-1.6, 0.8), (1.2, -0.8), (1.2, 0.8)] {
            s.block(c, [x, z, 0.9, 0.8], y + 0.8, y + 2.6);
        }
        s.taper(c, [-0.2, 0., 4.2, 2.3], y + 2.4, y + 4.7, [3.2, 1.3]);
        s.taper(c, [2.5, 0., 1.7, 1.5], y + 3., y + 4.8, [1.1, 1.]);
        s.beam(
            c,
            Vec3::new(3.1, y + 4., 0.),
            Vec3::new(3.9, y + 1.2, 0.),
            0.5,
        );
        for z in [-0.9, 0.9] {
            s.block(tone(c, -10), [2., z, 1.3, 0.14], y + 2.9, y + 4.6);
        }
    });
}

/// The ground round a mosque, with houses on it.
fn village(s: &mut Site, n: usize, y: f32, tin: bool) {
    for i in 0..n {
        let a = TAU * (i as f32 + 0.3) / n as f32;
        let p = Vec2::from_angle(a) * Vec2::new(64., 55.) * (0.86 + 0.24 * odd(i));
        if p.y > 30. && p.x.abs() < 24. {
            continue;
        }
        if tin && i % 3 == 0 {
            s.block([206, 158, 116], [p.x, p.y, 7., 5.], y - 0.5, y + 2.8);
            s.ridged(TIN, [p.x, p.y, 7.6, 5.6], y + 2.7, 0.9);
        } else if i % 3 == 1 {
            hut(s, p, y - 0.1, 2.5);
        } else {
            mudhouse(
                s,
                tone(MUD, (i % 4) as i32 * 7 - 12),
                [p.x, p.y, 7., 5.],
                y,
                3.,
            );
        }
    }
}

/// Ouahabou. It's the old mosque, and it's got the man who started the village in it. He's having a rest.
pub(super) fn ouahabou(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [92., 80.];
    ground(s, half, [60, 54], |_| LOW + 0.7, |p, _, _| red(p, 0.4));
    let y = LOW + 0.7;
    let c: Colour = if now { [186, 132, 96] } else { [202, 146, 104] };
    s.block(c, [0., 0., 22., 15.], y - 0.8, y + 4.2);
    s.block(tone(c, -18), [0., 0., 20.6, 13.6], y + 4.1, y + 4.26);
    let [a, b, d, e] = [(-11., -7.5), (11., -7.5), (11., 7.5), (-11., 7.5)].map(Vec2::from);
    ribbed(s, c, [a, b], [y, 4.4], 7);
    ribbed(s, c, [b, d], [y, 4.4], 5);
    ribbed(s, c, [d, e], [y, 4.4], 7);
    ribbed(s, c, [e, a], [y, 4.4], 5);
    spike(s, c, Vec2::new(0., -8.6), y, [5.2, 1.9, 10.4], 5);
    spike(s, tone(c, -6), Vec2::new(8.6, 6.4), y, [4., 1.5, 7.8], 4);
    for x in [-5., 1.4] {
        s.patch(DARK, Vec3::new(x, y, 8.06), Vec2::Y, [-0.6, 0.6], [0., 2.2]);
    }
    let [a, b, d, e] = [(-17., 10.), (17., 10.), (17., 26.), (-17., 26.)].map(Vec2::from);
    for [p, q] in [
        [a, e],
        [b, d],
        [e, e + Vec2::new(13., 0.)],
        [d, d - Vec2::new(13., 0.)],
    ] {
        s.walling(tone(c, -8), [p, q], 0.6, [y - 0.5, y + 1.7]);
    }
    // That's where he is.
    s.block(WHITE, [-13., 15., 1.2, 2.4], y - 0.3, y + 0.62);
    village(s, if now { 21 } else { 14 }, y, now);
    let tree = Vec2::new(-26., 20.);
    bush(s, tree, y, 9., 2);
    if now {
        for (x, z) in [(-9., 9.6), (-3.6, 9.8)] {
            s.rod(
                OAK,
                Vec3::new(x, y - 0.2, z + 1.4),
                Vec3::new(x, y + 4.3, z - 0.9),
                0.08,
            );
            s.rod(
                OAK,
                Vec3::new(x + 0.7, y - 0.2, z + 1.4),
                Vec3::new(x + 0.7, y + 4.3, z - 0.9),
                0.08,
            );
        }
    }
    let n = if now { 14 } else { 30 };
    for i in 0..n {
        folk(s, &[(-12. + 24. * odd(i), 13. + 10. * odd(i + 50))], y);
    }
}

/// Barani. It's got three towers, because three's one of the good numbers.
pub(super) fn barani(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [92., 80.];
    ground(
        s,
        half,
        [60, 54],
        |_| LOW + 0.7,
        |p, _, _| mix(red(p, 0.2), [222, 182, 132], 0.5),
    );
    let y = LOW + 0.7;
    let c: Colour = [206, 162, 118];
    s.block(c, [0., 0., 28., 17.], y - 0.8, y + 4.8);
    s.block(tone(c, -18), [0., 0., 26.6, 15.6], y + 4.7, y + 4.86);
    for x in [-9., 0., 9.] {
        let h = if x == 0. { 11.6 } else { 8.8 };
        spike(s, c, Vec2::new(x, 9.2), y, [4.6, 1.8, h], 4);
    }
    for i in 0..8 {
        let x = -13. + 26. * i as f32 / 7.;
        s.taper(c, [x, -8.8, 1.7, 1.7], y - 0.8, y + 5.4, [0.9, 0.9]);
        if i < 4 {
            for d in [-1., 1.] {
                let z = -6. + 4. * i as f32;
                s.taper(c, [14.2 * d, z, 1.7, 1.7], y - 0.8, y + 5.4, [0.9, 0.9]);
            }
        }
    }
    for x in [-4.6, 4.6] {
        s.patch(DARK, Vec3::new(x, y, 8.54), Vec2::Y, [-0.7, 0.7], [0., 2.4]);
    }
    village(s, if now { 19 } else { 15 }, y, now);
    if now {
        for i in 0..22 {
            folk(s, &[(-12. + 24. * odd(i), 15. + 14. * odd(i + 50))], y);
        }
    } else {
        // Everybody's got a bucket. That's how you build it. You only need mud and everybody.
        for i in 0..36 {
            let t = i as f32 / 35.;
            let p = Vec2::new(-10. + 34. * t, 15. + 22. * t + 2. * (i % 2) as f32);
            folk(s, &[(p.x, p.y)], y);
        }
        for i in 0..5 {
            let p = Vec2::new(25. + 3.4 * i as f32, 40. + 2. * odd(i));
            s.boulder([142, 98, 70], p, y - 0.4, 1.8);
        }
        for x in [-9., 0., 9.] {
            s.rod(
                OAK,
                Vec3::new(x - 1., y - 0.2, 14.),
                Vec3::new(x - 1., y + 6., 11.),
                0.09,
            );
            s.rod(
                OAK,
                Vec3::new(x, y - 0.2, 14.),
                Vec3::new(x, y + 6., 11.),
                0.09,
            );
        }
    }
}

/// The Great Mosque of Porto-Novo. It looks like a church from Brazil because the people who built it had come home from Brazil.
pub(super) fn porto_novo(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let half = [78., 70.];
    ground(s, half, [44, 40], |_| LOW + 0.7, |p, _, _| red(p, 0.2));
    let y = LOW + 0.7;
    let old = phase == "worn";
    let fade = |c: Colour| if old { mix(c, [146, 132, 112], 0.5) } else { c };
    let wall = fade([232, 196, 112]);
    let trim = fade([242, 236, 220]);
    let blue = fade([92, 142, 176]);
    let pink = fade([206, 112, 92]);
    s.block(wall, [0., -4., 15., 30.], y - 0.8, y + 8.);
    s.ridged(
        if old { [146, 92, 66] } else { [176, 82, 58] },
        [0., -4.5, 16., 31.],
        y + 7.9,
        3.4,
    );
    for d in [-1., 1.] {
        s.block(tone(wall, -10), [9.4 * d, -5., 4., 27.], y - 0.8, y + 4.4);
        s.block(tone(trim, -20), [9.4 * d, -5., 4.4, 27.4], y + 4.3, y + 4.7);
        for k in 0..6 {
            let z = -15.6 + 4.2 * k as f32;
            s.light(
                DARK,
                Vec3::new(11.42 * d, y + 1.2, z),
                Vec2::new(d, 0.),
                [1.2, 2.4],
                true,
            );
            s.light(
                DARK,
                Vec3::new(7.52 * d, y + 5.3, z),
                Vec2::new(d, 0.),
                [1., 1.8],
                true,
            );
        }
    }
    // The front. It's got scrolls, and pillars that aren't holding anything up.
    s.block(wall, [0., 11.6, 12., 1.6], y - 0.8, y + 9.6);
    s.taper(blue, [0., 11.6, 8.6, 1.5], y + 9.5, y + 13., [1.6, 1.4]);
    for (v, c) in [(4.6, trim), (9.3, trim)] {
        s.block(c, [0., 11.8, 12.4, 1.8], y + v, y + v + 0.5);
    }
    for i in 0..5 {
        let x = -5.2 + 2.6 * i as f32;
        s.post(
            pink,
            Vec2::new(x, 12.6),
            &[(0.34, y - 0.4), (0.3, y + 4.7)],
            8,
        );
        s.post(
            trim,
            Vec2::new(x, 12.6),
            &[(0.3, y + 5.), (0.26, y + 9.4)],
            8,
        );
    }
    for i in 0..4 {
        let x = -3.9 + 2.6 * i as f32;
        s.light(
            DARK,
            Vec3::new(x, y + 5.8, 12.43),
            Vec2::Y,
            [1.1, 2.4],
            true,
        );
        if i % 3 != 0 {
            s.patch(
                DARK,
                Vec3::new(x, y, 12.45),
                Vec2::Y,
                [-0.7, 0.7],
                [0., 3.4],
            );
        }
    }
    for d in [-1., 1.] {
        // A tower each side, and it gets thinner, and then it's got a hat.
        let x = 8.4 * d;
        s.block(wall, [x, 11., 4.8, 4.8], y - 0.8, y + 9.6);
        s.block(trim, [x, 11., 5.2, 5.2], y + 9.5, y + 10.);
        s.block(blue, [x, 11., 4., 4.], y + 9.9, y + 14.);
        s.block(trim, [x, 11., 4.4, 4.4], y + 13.9, y + 14.4);
        s.post(
            pink,
            Vec2::new(x, 11.),
            &[
                (1.7, y + 14.3),
                (1.7, y + 15.),
                (1.3, y + 16.2),
                (0.3, y + 17.2),
                (0., y + 18.4),
            ],
            10,
        );
        for v in [1.4, 5.8, 10.8] {
            let z = if v > 9. { 13.03 } else { 13.43 };
            s.light(DARK, Vec3::new(x, y + v, z), Vec2::Y, [1.1, 2.3], true);
        }
    }
    if old {
        // It had a new one built next to it, so nobody was looking after it.
        s.block([226, 222, 210], [27., -6., 17., 24.], y - 0.8, y + 7.);
        for z in [-16., 4.] {
            s.post(
                [226, 222, 210],
                Vec2::new(20., z),
                &[
                    (1.3, y - 0.5),
                    (1.1, y + 17.),
                    (1.5, y + 17.3),
                    (0., y + 18.2),
                ],
                10,
            );
        }
        s.post(
            [112, 152, 122],
            Vec2::new(27., -6.),
            &[
                (4.6, y + 6.9),
                (4., y + 9.4),
                (2.2, y + 11.4),
                (0., y + 12.2),
            ],
            14,
        );
    }
    for i in 0..16 {
        let a = TAU * (i as f32 + 0.4) / 16.;
        let p = Vec2::from_angle(a) * Vec2::new(57., 50.);
        if p.y > 24. && p.x.abs() < 22. {
            continue;
        }
        let c = [[196, 132, 96], [222, 192, 146], [202, 162, 122]][i % 3];
        s.block(c, [p.x, p.y, 9., 7.], y - 0.6, y + 3.4);
        s.ridged(
            [[156, 92, 66], TIN][usize::from(old && i % 2 == 0)],
            [p.x, p.y, 9.8, 7.8],
            y + 3.3,
            1.7,
        );
    }
    for (x, z) in [(-24., 30.), (26., 34.)] {
        palm(s, Vec2::new(x, z), y, 10.);
    }
    for i in 0..24 {
        folk(s, &[(-12. + 24. * odd(i), 18. + 16. * odd(i + 50))], y);
    }
}

/// The Door of No Return. It's a door with the sea in it. There isn't a house.
pub(super) fn door(s: &mut Site) {
    let half = [92., 84.];
    let high = |p: Vec2| LOW + 1.1 * ease(50., 34., p.y + 2. * (0.06 * p.x).sin());
    ground(s, half, [74, 68], high, |p, y, _| {
        if y < LOW + 0.12 {
            return mix([62, 122, 138], [226, 232, 226], ease(50., 46., p.y) * 0.7);
        }
        mix([222, 192, 146], [202, 156, 112], ease(10., -30., p.y))
    });
    let y = LOW + 1.1;
    let c: Colour = [216, 146, 92];
    let pale: Colour = [238, 222, 192];
    s.block(pale, [0., 0., 34., 17.], y - 0.8, y + 0.7);
    s.block(tone(pale, -12), [0., 0., 30., 14.], y + 0.6, y + 1.3);
    let y = y + 1.2;
    for d in [-1., 1.] {
        s.taper(c, [8.4 * d, 0., 6., 4.6], y - 0.4, y + 11.2, [5.2, 4.]);
        for k in 0..3 {
            // People, all in a row, and they've all got their hands behind them.
            let v = y + 1.3 + 3.2 * k as f32;
            s.block(
                pale,
                [8.4 * d, 0., 5.9 - 0.2 * k as f32, 4.7 - 0.2 * k as f32],
                v - 0.5,
                v - 0.2,
            );
            if s.near() {
                for i in 0..5 {
                    let x = 8.4 * d - 2. + i as f32;
                    for z in [-1., 1.] {
                        let w = 2.3 - 0.085 * (v - y);
                        s.block([132, 76, 50], [x, z * w, 0.34, 0.2], v, v + 1.3);
                        s.boulder([132, 76, 50], Vec2::new(x, z * w), v + 1.3, 0.2);
                    }
                }
            }
        }
    }
    s.block(c, [0., 0., 24., 4.4], y + 11.1, y + 15.4);
    s.block(pale, [0., 0., 25., 5.], y + 15.3, y + 16.);
    s.block(pale, [0., 0., 24.6, 4.8], y + 10.9, y + 11.3);
    for z in [-1., 1.] {
        for i in 0..s.steps(26, 13, 0) {
            // Two lines of people, and they're walking to the boats, and nobody in the picture's got a face.
            let x = -10.8 + 21.6 * (i as f32 + 0.5) / s.steps(26, 13, 1) as f32;
            s.block([132, 76, 50], [x, 2.22 * z, 0.4, 0.2], y + 12., y + 13.8);
            s.boulder([132, 76, 50], Vec2::new(x, 2.22 * z), y + 13.7, 0.24);
        }
    }
    for (x, z) in [(-20., 10.), (20., 10.), (-20., -10.), (20., -10.)] {
        // Ghosts, sort of. They're made of metal. They've come to see everyone's all right.
        let y = y - 1.2;
        s.block([92, 86, 80], [x, z, 2., 2.], y - 0.5, y + 0.9);
        s.post(
            [122, 92, 62],
            Vec2::new(x, z),
            &[(0.9, y + 0.8), (0.7, y + 2.4), (0.4, y + 3.4), (0., y + 4.)],
            7,
        );
    }
    for i in 0..s.steps(14, 14, 8) {
        let p = Vec2::new(-74. + 148. * odd(i), -24. - 32. * odd(i + 30));
        if inside(p, half, 0.84) && p.x.abs() > 9. {
            palm(s, p, high(p), 9. + 3. * odd(i));
        }
    }
    folk(
        s,
        &[
            (-3., 14.),
            (-1.6, 14.4),
            (4., 20.),
            (1., -14.),
            (2.4, -14.6),
            (-9., 26.),
            (9., -18.),
        ],
        high(Vec2::new(0., 14.)),
    );
    folk(s, &[(0.8, 1.)], y);
}
