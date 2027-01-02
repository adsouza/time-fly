//! People who sat very still, and people who went round and round.
use super::*;

/// Sheikh Ahmad's grave, in Torbat-e Jam. He hasn't got a roof, because he didn't want one. So they built everybody else's roof all round him.
pub(super) fn jam(s: &mut Site) {
    let (now, tomb) = (s.phase == Some("now"), s.phase == Some("tomb"));
    let half = [135., 145.];
    flat(s, half, 3., |p| {
        let green = ease(40., 52., p.x.abs()).max(ease(58., 66., p.y));
        mix(
            [208, 186, 150],
            mix([126, 150, 92], [176, 166, 116], 0.5 + 0.8 * slow(p, 0.06)),
            if tomb { 0.4 * green } else { green },
        )
    });
    let y = LOW + 3.;
    let c: Colour = [208, 170, 124];
    let blue: Colour = [44, 148, 168];
    // The grave. There's some rocks, and a tree that came up by itself.
    s.block([222, 214, 200], [0., 22., 9., 13.], y - 0.5, y + 0.62);
    for i in 0..s.steps(22, 12, 6) {
        let p = Vec2::new(0., 22.) + Vec2::from_angle(0.9 * i as f32) * Vec2::new(2.4, 4.6);
        s.boulder([176, 166, 152], p, y + 0.5, 0.55 + 0.3 * odd(i));
    }
    bush(s, Vec2::new(0., 16.6), y, 11., 3);
    // His room, with the wobbly star for a ceiling. It's ten steps across.
    s.block(c, [0., -14., 13., 13.], y - 1., y + 11.);
    s.post(
        tone(c, 6),
        Vec2::new(0., -14.),
        &[(6., y + 10.9), (5.8, y + 13.)],
        s.steps(16, 12, 8),
    );
    s.dome_on(tone(c, 12), [0., -14.], y + 12.9, 5.8, 5.2);
    if tomb {
        s.light(SHADE, Vec3::new(0., y, -7.44), Vec2::Y, [3., 5.], true);
        homes(s, c, 30, half, y, |p| p.length() < 46.);
        bush(s, Vec2::new(-34., 40.), y, 20., 1);
        crowd(s, 12, [0., 30., 26., 30.], y);
        return;
    }
    // The big arch. It's thirty-three metres, and it's only for walking under once.
    let (w, h) = (24., 33.);
    for k in [-1., 1.] {
        s.block(
            tone(c, (4. * k) as i32),
            [9.2 * k, 0., 5.6, 15.],
            y - 1.,
            y + h,
        );
        for (i, lo) in [3., 11., 19.].into_iter().enumerate() {
            s.light(
                if i == 1 { blue } else { tone(c, -30) },
                Vec3::new(9.2 * k, y + lo, 7.56),
                Vec2::Y,
                [2.9, 6.4],
                true,
            );
        }
        s.post(
            tone(c, 8),
            Vec2::new(11.4 * k, 6.6),
            &[(1.3, y - 1.), (1.1, y + h + 2.)],
            s.steps(12, 8, 6),
        );
    }
    s.block(tone(c, -12), [0., -5.5, 13., 3.], y - 1., y + h - 0.3);
    let n = s.steps(12, 8, 4);
    for i in 0..n {
        let at = |i: usize| {
            let t = 2. * i as f32 / n as f32 - 1.;
            (6.42 * t, y + 18. + 9. * (1. - t.abs().powf(1.7)).max(0.))
        };
        let ((a, u), (b, v)) = (at(i), at(i + 1));
        s.block(
            tone(c, 3),
            [0.5 * (a + b), 0.5, b - a + 0.04, 13.6],
            u.min(v),
            y + h - 0.1,
        );
    }
    s.block(
        tone(c, 9),
        [0., 7.3, w - 0.6, 0.9],
        y + h - 0.3,
        y + h + 1.2,
    );
    s.patch(
        blue,
        Vec3::new(0., y + 28.4, 7.37),
        Vec2::Y,
        [-6.2, 6.2],
        [0., 2.6],
    );
    s.light(
        [72, 56, 50],
        Vec3::new(0., y, -3.94),
        Vec2::Y,
        [3.2, 5.],
        true,
    );
    s.light(blue, Vec3::new(0., y + 7., -3.94), Vec2::Y, [5.4, 8.], true);
    // Next door's on both sides. Everybody wanted to be next door.
    for (r, h, d) in [
        ([20., -2., 15., 20.], 8.5, 4.6),
        ([-20., -2., 15., 18.], 8., 4.2),
        ([26., 22., 12., 22.], 7., 3.8),
    ] {
        s.block(tone(c, (r[0] * 0.2) as i32), r, y - 1., y + h);
        s.block(
            tone(c, 12),
            [r[0], r[1], r[2] + 0.6, r[3] + 0.6],
            y + h - 0.1,
            y + h + 0.5,
        );
        s.dome_on(tone(c, 9), [r[0], r[1]], y + h + 0.3, d, 0.8 * d);
        let z = r[1] + 0.5 * r[3];
        arches(
            s,
            tone(c, -52),
            [Vec2::new(r[0] - 6., z), Vec2::new(r[0] + 6., z)],
            Vec2::Y,
            3,
            y + 0.5,
            [2.8, 5.],
        );
    }
    // The blue one. It's wearing writing.
    let p = Vec2::new(25., 42.);
    s.block(c, [p.x, p.y, 13., 13.], y - 1., y + 9.);
    s.post(
        tone(c, 8),
        p,
        &[(4.6, y + 8.9), (4.6, y + 14.5)],
        s.steps(20, 14, 8),
    );
    s.post(
        blue,
        p,
        &[(4.68, y + 11.8), (4.68, y + 13.6)],
        s.steps(20, 14, 8),
    );
    s.post(
        tone(blue, 12),
        p,
        &[
            (4.7, y + 14.4),
            (5.1, y + 16.),
            (4.4, y + 18.6),
            (2.4, y + 20.8),
            (0., y + 21.8),
        ],
        s.steps(20, 14, 8),
    );
    s.light(SHADE, Vec3::new(18.44, y, p.y), -Vec2::X, [3., 5.6], true);
    // The new mosque, round the back. It's new for 1443.
    s.block(tone(c, -5), [0., -48., 34., 48.], y - 1., y + 6.4);
    for i in 0..s.steps(40, 40, 0) {
        let q = Vec2::new(-12.6 + 8.4 * (i % 4) as f32, -28.6 - 4.4 * (i / 4) as f32);
        s.dome_on(tone(c, 7), [q.x, q.y], y + 6.3, 1.9, 1.3);
    }
    yard(s, tone(c, 4), [2., 27., 78., 62.], 1.6, [y - 1., y + 4.4]);
    s.block(tone(c, 9), [0., 58., 13., 5.], y - 1., y + 9.);
    s.light(SHADE, Vec3::new(0., y, 60.56), Vec2::Y, [4., 6.4], true);
    s.light(SHADE, Vec3::new(0., y, 55.44), -Vec2::Y, [4., 6.4], true);
    for i in 0..s.steps(60, 40, 14) {
        let q = Vec2::from_angle(2.4 * i as f32) * (72. + 34. * odd(i));
        if on(1.1 * q, half) && (now || i % 3 == 0) {
            bush(s, q, y - 0.1, 5. + 4. * odd(i + 2), i);
        }
    }
    crowd(s, 24, [-12., 34., 36., 34.], y);
}

/// Alahan. Two churches on a shelf, halfway up a mountain, with a long porch between so you don't get rained on when you change your mind.
pub(super) fn alahan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 130.];
    let high = |p: Vec2| {
        LOW + 24. + 26. * ease(-20., -84., p.y) - 20. * ease(18., 96., p.y)
            + 2.4 * slow(p, 0.06) * ease(14., 34., (p.y + 2.).abs())
    };
    ground(s, half, [110, 74], high, |p, _, steep| {
        mix(
            mix([188, 170, 128], [148, 148, 96], 0.5 + 0.9 * slow(p, 0.07)),
            [206, 190, 158],
            ease(0.3, 0.75, steep),
        )
    });
    let y = LOW + 24.;
    let c: Colour = [224, 200, 156];
    // The east church. It's still got nearly everything except a lid.
    let x = 50.;
    for (k, r) in [
        [x, -7.1, 23., 1.2],
        [x, 7.1, 23., 1.2],
        [x - 11., 0., 1.2, 13.],
        [x + 11., 0., 1.2, 13.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * k as i32 - 4), r, y - 4., y + 8.4);
    }
    s.block(tone(c, 10), [x, 0., 20., 12.6], y - 2., y + 0.62);
    yard(s, tone(c, 5), [x + 1., 0., 9., 9.], 1., [y + 7., y + 14.]);
    for k in [-1., 1.] {
        for u in [-3.5, 5.5] {
            s.post(
                tone(c, 8),
                Vec2::new(x + u, 4. * k),
                &[(0.62, y + 0.5), (0.5, y + 7.2)],
                s.steps(10, 7, 4),
            );
        }
        let d = Vec2::Y * k;
        arches(
            s,
            SHADE,
            [Vec2::new(x - 9., 7.7 * k), Vec2::new(x + 9., 7.7 * k)],
            d,
            5,
            y + 3.6,
            [1.3, 2.8],
        );
        arches(
            s,
            SHADE,
            [Vec2::new(x - 2.5, 4.5 * k), Vec2::new(x + 4.5, 4.5 * k)],
            d,
            2,
            y + 10.,
            [1.4, 2.4],
        );
    }
    for u in [-4.4, 0., 4.4] {
        s.light(
            SHADE,
            Vec3::new(x - 11.66, y, u),
            -Vec2::X,
            [
                if u == 0. { 2.2 } else { 1.5 },
                if u == 0. { 4.4 } else { 3.2 },
            ],
            true,
        );
    }
    // The west church. It's the big one, so it's had further to fall.
    let w = -84.;
    s.block(tone(c, 8), [w, 0., 35., 15.], y - 3., y + 0.62);
    if now {
        for (k, r) in [
            [w, -7.5, 36., 1.2],
            [w, 7.5, 36., 1.2],
            [w - 17.4, 0., 1.2, 14.],
        ]
        .into_iter()
        .enumerate()
        {
            s.broken(tone(c, 3 * k as i32), r, y + 0.1, 2.6);
        }
        s.block(c, [w - 17.4, -2.6, 1.6, 1.4], y, y + 5.2);
        s.block(c, [w - 17.4, 2.6, 1.6, 1.4], y, y + 5.2);
        s.block(tone(c, 9), [w - 17.4, 0., 1.8, 7.2], y + 5.1, y + 6.1);
        bits(s, c, 60, [w, 2., 46., 22.], y);
    } else {
        for (k, r) in [
            [w, -7.5, 36., 1.2],
            [w, 7.5, 36., 1.2],
            [w - 17.4, 0., 1.2, 14.],
            [w + 17.4, 0., 1.2, 14.],
        ]
        .into_iter()
        .enumerate()
        {
            s.block(tone(c, 3 * k as i32 - 4), r, y - 4., y + 6.6);
        }
        s.block(c, [w, 0., 35., 8.4], y + 6., y + 9.6);
        s.ridged([186, 102, 72], [w, 0., 37., 9.6], y + 9.5, 3.2);
        for k in [-1., 1.] {
            s.beam(
                [176, 98, 70],
                Vec3::new(w - 18., y + 7.7, 6.2 * k),
                Vec3::new(w + 18., y + 7.7, 6.2 * k),
                2.6,
            );
            arches(
                s,
                SHADE,
                [Vec2::new(w - 16., 8.1 * k), Vec2::new(w + 16., 8.1 * k)],
                Vec2::Y * k,
                7,
                y + 2.6,
                [1.4, 2.6],
            );
        }
        s.light(
            SHADE,
            Vec3::new(w - 18.06, y + 0.4, 0.),
            -Vec2::X,
            [2.6, 4.4],
            true,
        );
        s.post(
            [186, 102, 72],
            Vec2::new(x + 1., 0.),
            &[(6.8, y + 13.9), (0., y + 18.)],
            4,
        );
        s.ridged([186, 102, 72], [x - 7.5, 0., 8., 15.4], y + 8.3, 3.);
        s.ridged([186, 102, 72], [x + 8.8, 0., 6.6, 15.4], y + 8.3, 3.);
    }
    // The porch. You can walk from one to the other and never get a wet hat.
    s.block(tone(c, 6), [-14., -4., 106., 5.], y - 2., y + 0.62);
    for i in 0..28 {
        let u = -65. + 3.85 * i as f32;
        let stump = now && i % 7 != 2;
        let h = if stump { 0.7 + 1.1 * odd(i) } else { 4.4 };
        s.post(
            tone(c, (i as i32 * 5) % 13 - 6),
            Vec2::new(u, -1.9),
            &[(0.42, y + 0.5), (0.36, y + 0.6 + h)],
            s.steps(8, 6, 4),
        );
    }
    if now {
        s.broken(tone(c, -5), [-14., -6.4, 106., 0.9], y + 0.1, 1.9);
    } else {
        s.block(tone(c, -5), [-14., -6.4, 106., 0.9], y - 3., y + 5.4);
        s.taper(
            [186, 102, 72],
            [-14., -4.2, 108., 5.8],
            y + 4.9,
            y + 6.2,
            [107., 1.6],
        );
    }
    // Some of them lived in holes, up the back. It's very quiet and nobody can borrow your chair.
    for i in 0..9 {
        let q = Vec2::new(-130. + 27. * i as f32, -43. - 7. * odd(i));
        let g = high(q);
        s.block([196, 180, 150], [q.x, q.y - 3., 9., 9.], g - 7., g + 4.4);
        for (k, u) in [-5.2, 0., 5.2].into_iter().enumerate() {
            let up = if k == 1 { g + 4.2 } else { g + 0.4 };
            s.boulder([190, 174, 144], q + Vec2::new(u, -2.6), up, 3.4);
        }
        s.light(
            SHADE,
            Vec3::new(q.x, g - 1., q.y + 1.56),
            Vec2::Y,
            [2.4, 3.6],
            true,
        );
    }
    for i in 0..s.steps(120, 80, 22) {
        let q =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.77 * (i as f32 / 120.).sqrt());
        if q.y < -60. || q.y > 20. {
            bush(s, q, high(q) - 0.2, 4. + 3. * odd(i), i);
        }
    }
    let t = Vec2::new(0., -86.);
    bush(s, t, high(t), 9., 2);
    if now {
        for i in 0..8 {
            let q = Vec2::new(-30. + 9. * i as f32, 16. + 6. * odd(i));
            beast(s, GOAT, q, 5. * odd(i + 2), high(q));
        }
    }
    crowd(s, if now { 6 } else { 18 }, [-20., 6., 110., 5.], y);
}

/// Mevlana's place, in Konya. He said come, whoever you are. So I did. Then somebody opened a window for me.
pub(super) fn mevlana(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [125., 120.];
    flat(s, half, 3., |p| {
        let garden = ease(4., 8., p.y - 34.).max(ease(4., 8., p.x - 44.));
        mix([214, 204, 186], [112, 152, 84], garden * 0.9)
    });
    let y = LOW + 3.;
    let c: Colour = [222, 204, 172];
    let lead: Colour = [134, 144, 154];
    let green: Colour = [32, 156, 142];
    s.block([226, 218, 204], [-4., 0., 86., 66.], y - 1., y + 0.62);
    let y = y + 0.62;
    // Two squares side by side. One's for him, and one's for going round in.
    s.block(c, [21., 9., 32., 21.], y - 1.6, y + 9.);
    s.block(tone(c, -6), [20., -11., 34., 20.], y - 1.6, y + 9.6);
    for r in [[21., 9., 33., 22.], [20., -11.4, 35., 20.6]] {
        s.block(
            tone(c, 10),
            r,
            y + r[1] * 0.02 + 9.1,
            y + r[1] * 0.02 + 10.1,
        );
    }
    for (q, r) in [
        (Vec2::new(14., -12.), 7.2),
        (Vec2::new(29., -12.), 6.6),
        (Vec2::new(11.5, 12.), 4.2),
        (Vec2::new(20.5, 12.), 4.2),
    ] {
        let n = s.steps(20, 14, 8);
        s.post(tone(c, 4), q, &[(r, y + 9.), (r, y + 11.8)], n);
        s.dome_on(lead, [q.x, q.y], y + 11.7, r, 0.72 * r);
        s.post(
            [226, 190, 92],
            q,
            &[(0.12, y + 11. + 0.72 * r), (0., y + 13.6 + 0.72 * r)],
            5,
        );
        for i in 0..if s.near() { 10 } else { 0 } {
            let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 10.);
            let at = q + (r + 0.03) * d;
            s.light(SHADE, Vec3::new(at.x, y + 10.2, at.y), d, [0.8, 1.3], true);
        }
    }
    // The green one. It's got sixteen folds, like a skirt that's just stopped.
    let p = Vec2::new(30.5, 9.);
    s.block(tone(c, 5), [p.x, p.y, 12., 12.], y + 8.9, y + 11.6);
    s.post(green, p, &[(4.6, y + 11.5), (4.6, y + 19.)], 16);
    for i in 0..s.steps(16, 16, 0) {
        let q = p + 4.4 * Vec2::from_angle(TAU * i as f32 / 16.);
        s.post(
            tone(green, if i % 2 == 0 { 10 } else { -6 }),
            q,
            &[(0.86, y + 11.4), (0.86, y + 18.9)],
            7,
        );
    }
    s.post([52, 92, 152], p, &[(5.3, y + 17.3), (5.3, y + 18.5)], 16);
    s.post(tone(green, 6), p, &[(5.5, y + 18.9), (0., y + 24.8)], 16);
    for i in 0..if s.near() { 16 } else { 0 } {
        let d = 5.5 * Vec2::from_angle(TAU * (i as f32 + 0.5) / 16.);
        s.beam(
            tone(green, -16),
            Vec3::new(p.x + d.x, y + 18.9, p.y + d.y),
            Vec3::new(p.x, y + 24.7, p.y),
            0.26,
        );
    }
    s.post(
        [226, 190, 92],
        p,
        &[(0.3, y + 24.3), (0.1, y + 25.4), (0., y + 27.)],
        6,
    );
    minaret(s, tone(c, 6), lead, Vec2::new(1.6, 16.6), y, [1.5, 31.]);
    arches(
        s,
        [92, 86, 84],
        [Vec2::new(5., 19.5), Vec2::new(37., 19.5)],
        Vec2::Y,
        5,
        y + 3.,
        [1.8, 3.6],
    );
    arches(
        s,
        [92, 86, 84],
        [Vec2::new(3., -5.), Vec2::new(3., -20.)],
        -Vec2::X,
        4,
        y + 2.6,
        [1.8, 3.8],
    );
    s.light(SHADE, Vec3::new(4.94, y, 9.), -Vec2::X, [3., 5.], true);
    // Seventeen little bedrooms in a row with a chimney each. You had to stay in the kitchen a thousand and one days before you got one.
    for i in 0..17 {
        let (q, d) = if i < 9 {
            (Vec2::new(-40., -27. + 5.2 * i as f32), Vec2::X)
        } else {
            (Vec2::new(-34. + 5.2 * (i - 9) as f32, -31.), Vec2::Y)
        };
        let (l, w) = if d.x == 0. { (5.2, 7.) } else { (7., 5.2) };
        s.block(tone(c, (i * 5) % 9 - 4), [q.x, q.y, l, w], y - 1.6, y + 4.);
        s.dome_on(lead, [q.x, q.y], y + 3.9, 2.3, 1.5);
        let k = q - 2.9 * d;
        s.block(tone(c, 9), [k.x, k.y, 0.9, 0.9], y + 3.5, y + 7.2);
        s.taper(lead, [k.x, k.y, 1.3, 1.3], y + 7.1, y + 8., [0.1, 0.1]);
        let f = q + 3.56 * d;
        s.light([112, 76, 56], Vec3::new(f.x, y, f.y), d, [1.3, 2.5], true);
    }
    // The tap with a roof. It's for washing your feet, and I've got six.
    let f = Vec2::new(-16., 6.);
    let n = s.steps(12, 8, 6);
    s.post([236, 232, 224], f, &[(3.3, y - 0.4), (3.3, y + 1.)], n);
    s.post([92, 162, 176], f, &[(2.9, y + 0.9), (2.9, y + 1.06)], n);
    for i in 0..8 {
        let q = f + 4.6 * Vec2::from_angle(TAU * i as f32 / 8.);
        s.post([236, 232, 224], q, &[(0.2, y - 0.4), (0.17, y + 3.9)], 6);
    }
    s.post(lead, f, &[(6., y + 3.8), (5.6, y + 4.2), (0., y + 6.4)], n);
    s.block(tone(c, 3), [-41., 22., 5., 9.], y - 1.6, y + 6.6);
    s.light(
        SHADE,
        Vec3::new(-43.56, y - 0.5, 22.),
        -Vec2::X,
        [3., 4.6],
        true,
    );
    yard(s, tone(c, -4), [-2., 0., 86., 68.], 0.9, [y - 1.6, y + 2.8]);
    for i in 0..46 {
        let q = Vec2::from_angle(2.4 * i as f32) * (30. + 64. * (i as f32 / 46.));
        let out = q.y > 40. || q.x > 50. || q.y < -42. || q.x < -52.;
        if !out || !on(1.08 * q, half) {
            continue;
        }
        if now || q.y > 40. {
            let red = (i as i32 * 7) % 15;
            for k in 0..if s.near() { 4 } else { 0 } {
                let d = 2.4 * Vec2::from_angle(1.57 * k as f32 + 0.4);
                let pink: Colour = [[226, 62, 92], [242, 176, 186], [212, 42, 62]][(i + k) % 3];
                s.boulder(pink, q + d, y - 0.3, 0.8);
            }
            bush(s, q, y - 0.6, 6. + 0.2 * red as f32, i);
        } else {
            s.block(
                tone([212, 184, 146], i as i32 % 13 - 6),
                [q.x, q.y, 9., 8.],
                y - 1.6,
                y + 4.,
            );
        }
    }
    // They hold one hand up and one hand down, and they never fall over. I've tried it. I fell over.
    for i in 0..if s.near() { 7 } else { 0 } {
        let q = Vec2::new(-18., -12.) + 5. * Vec2::from_angle(TAU * i as f32 / 7.);
        s.post(
            [246, 244, 238],
            q,
            &[
                (1.05, y + 0.1),
                (0.95, y + 0.25),
                (0.24, y + 1.),
                (0.2, y + 1.45),
            ],
            12,
        );
        s.post(
            [196, 152, 102],
            q,
            &[(0.13, y + 1.45), (0.13, y + 1.7), (0.11, y + 2.05)],
            7,
        );
        s.rod(
            [246, 244, 238],
            Vec3::new(q.x, y + 1.35, q.y),
            Vec3::new(q.x + 0.6, y + 1.85, q.y),
            0.06,
        );
        s.rod(
            [246, 244, 238],
            Vec3::new(q.x, y + 1.35, q.y),
            Vec3::new(q.x - 0.65, y + 1.15, q.y),
            0.06,
        );
    }
    crowd(s, if now { 30 } else { 12 }, [-20., 14., 34., 26.], y);
}

/// Mardin. It's a town on a slope, and everybody's roof is somebody else's front step. They look at Mesopotamia all day.
pub(super) fn mardin(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 230.];
    // Shelves, all the way up. Then there's a cliff with a castle on.
    let shelf = |z: f32| ((40. - z) / 17.).floor().clamp(-7., 9.);
    let high = |p: Vec2| {
        let z = p.y;
        LOW + 42.
            + 0.29 * (40. - z).clamp(-130., 170.)
            + 24. * ease(-132., -146., z + 5. * (0.05 * p.x).sin())
    };
    ground(s, half, [120, 130], high, |p, _, steep| {
        mix(
            mix([206, 184, 142], [172, 160, 112], 0.5 + 0.9 * slow(p, 0.05)),
            [186, 160, 122],
            ease(0.5, 1., steep),
        )
    });
    let c: Colour = [226, 198, 146];
    let mosque = |q: Vec2| q.x.abs() < 37. && (q.y - 2.).abs() < 27.;
    let school = |q: Vec2| (q.x - 78.).abs() < 31. && (q.y + 88.).abs() < 24.;
    for i in 0..250 {
        if !now && i % 5 > 2 {
            continue;
        }
        let row = i % 14;
        let z = 148. - 19. * row as f32;
        let x = -160. + 18.6 * (i / 14) as f32 + 6. * odd(i);
        let q = Vec2::new(x, z + 3. * odd(i + 9));
        if mosque(q) || school(q) || !on(1.1 * q, half) || q.y < -122. {
            continue;
        }
        let g = high(q);
        let h = 5. + 3.4 * odd(i + 5) + (shelf(q.y) as i32 % 2) as f32;
        let c = tone(c, (i as i32 * 7) % 19 - 10);
        let w = 12. + 4. * odd(i + 2);
        s.block(c, [q.x, q.y, w, 12.], g - 5., g + h);
        s.block(
            tone(c, 11),
            [q.x, q.y + 5.8, w + 0.3, 0.5],
            g + h - 0.1,
            g + h + 0.7,
        );
        let k = 3;
        arches(
            s,
            [112, 88, 68],
            [
                Vec2::new(q.x - 0.45 * w, q.y + 6.),
                Vec2::new(q.x + 0.45 * w, q.y + 6.),
            ],
            Vec2::Y,
            k,
            g + h - 4.,
            [1.5, 2.6],
        );
    }
    // The big mosque. It's got a dome like a lemon squeezer.
    let y = high(Vec2::new(0., -18.)) - 4.;
    s.block(tone(c, -8), [0., 2., 66., 48.], y - 16., y + 0.62);
    let y = y + 0.62;
    s.block(c, [0., 16., 60., 16.], y - 2., y + 8.);
    s.block(tone(c, 9), [0., 16., 61., 17.], y + 7.9, y + 8.6);
    let p = Vec2::new(0., 16.);
    s.post(tone(c, 3), p, &[(6.4, y + 8.), (6.4, y + 10.6)], 8);
    pumpkin(s, tone(c, 8), p, y + 10.4, 6., 7.);
    arches(
        s,
        SHADE,
        [Vec2::new(-28., 8.), Vec2::new(28., 8.)],
        -Vec2::Y,
        9,
        y,
        [3., 5.],
    );
    arches(
        s,
        [112, 88, 68],
        [Vec2::new(-28., 24.), Vec2::new(28., 24.)],
        Vec2::Y,
        9,
        y + 2.,
        [1.6, 3.4],
    );
    for k in [-1., 1.] {
        s.block(tone(c, 5), [29. * k, -6., 6., 28.], y - 1., y + 6.);
    }
    s.block(tone(c, -3), [0., -20.4, 62., 2.], y - 1., y + 6.6);
    let m = Vec2::new(24., -17.);
    if now {
        // It was hit by lightning, so this one's from 1889. It's all stripes and leaves and writing.
        let n = s.steps(18, 12, 8);
        s.block(tone(c, 4), [m.x, m.y, 7., 7.], y - 1., y + 13.);
        s.post(tone(c, 8), m, &[(2.7, y + 12.9), (2.5, y + 30.)], n);
        for lo in [17., 22., 27.] {
            s.post(tone(c, -22), m, &[(2.8, y + lo), (2.75, y + lo + 0.8)], n);
        }
        for i in 0..if s.near() { 10 } else { 0 } {
            let d = Vec2::from_angle(TAU * i as f32 / 10.);
            let q = m + 2.72 * d;
            s.light(
                tone(c, -34),
                Vec3::new(q.x, y + 18.4, q.y),
                d,
                [1., 3.],
                true,
            );
            s.light(
                tone(c, -34),
                Vec3::new(q.x, y + 23.4, q.y),
                d,
                [1., 3.],
                true,
            );
        }
        s.post(
            tone(c, 12),
            m,
            &[(2.5, y + 29.9), (3.7, y + 31.), (3.7, y + 32.)],
            n,
        );
        s.post(c, m, &[(1.9, y + 31.9), (1.9, y + 35.6)], n);
        pumpkin(s, tone(c, 6), m, y + 35.5, 2.1, 3.);
    } else {
        for q in [m, Vec2::new(-24., -17.)] {
            s.block(tone(c, 4), [q.x, q.y, 6.4, 6.4], y - 1., y + 14.);
            s.block(tone(c, 9), [q.x, q.y, 5.2, 5.2], y + 13.9, y + 24.);
            s.dome_on(tone(c, 4), [q.x, q.y], y + 23.9, 2.5, 2.6);
        }
    }
    // The school with two more lemon squeezers. And a door that's nearly all decoration.
    if now {
        let g = high(Vec2::new(78., -106.)) - 2.;
        s.block(tone(c, 2), [78., -90., 54., 30.], g - 18., g + 7.);
        s.block(tone(c, 10), [78., -90., 55., 31.], g + 6.9, g + 7.7);
        for u in [-20., 20.] {
            let q = Vec2::new(78. + u, -90.);
            s.post(tone(c, 3), q, &[(4.6, g + 7.5), (4.6, g + 9.8)], 8);
            pumpkin(s, tone(c, 9), q, g + 9.6, 4.3, 5.2);
        }
        s.block(tone(c, 7), [99., -74., 9., 3.], g - 12., g + 10.);
        s.light(
            SHADE,
            Vec3::new(99., g - 4., -72.44),
            Vec2::Y,
            [3.4, 7.],
            true,
        );
        arches(
            s,
            [112, 88, 68],
            [Vec2::new(54., -75.), Vec2::new(92., -75.)],
            Vec2::Y,
            7,
            g + 1.,
            [2., 3.6],
        );
    }
    // The castle. It's called the eagle's nest. I asked, and the eagle's moved.
    for i in 0..13 {
        let x = -120. + 20. * i as f32;
        let q = Vec2::new(x, -152. + 3. * odd(i));
        if !on(1.06 * q, half) {
            continue;
        }
        let g = high(q);
        if now {
            s.broken(tone(c, -14), [q.x, q.y, 20.4, 2.4], g - 1., 5.);
        } else {
            s.block(tone(c, -14), [q.x, q.y, 20.4, 2.4], g - 3., g + 6.5);
        }
        if i % 2 == 0 {
            s.block(tone(c, -8), [q.x, q.y + 1., 7., 7.], g - 5., g + 9.);
        }
    }
    for i in 0..s.steps(70, 46, 14) {
        let q = Vec2::new(-150. + 300. * odd(i), 60. + 110. * odd(i + 40));
        if on(1.1 * q, half) {
            bush(s, q, high(q) - 0.3, 5. + 3. * odd(i), i);
        }
    }
    crowd(s, if now { 20 } else { 14 }, [0., -6., 50., 20.], y);
}
