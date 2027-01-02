//! Places where you take your shoes off. I've got six feet. It takes ages.
use super::*;

/// A cone with ribs down it, like a folded umbrella.
fn cone(s: &mut Site, c: Colour, p: Vec2, [lo, h]: [f32; 2], r: f32) {
    s.post(
        c,
        p,
        &[(r, lo), (0.62 * r, lo + 0.45 * h), (0., lo + h)],
        12,
    );
    for i in 0..s.steps(12, 12, 6) {
        let a = Vec2::from_angle(TAU * (i as f32 + 0.5) / s.steps(12, 12, 6) as f32);
        let (foot, mid) = (p + a * r, p + a * 0.62 * r);
        let joint = Vec3::new(mid.x, lo + 0.45 * h, mid.y);
        s.beam(tone(c, 9), Vec3::new(foot.x, lo, foot.y), joint, 0.13 * r);
        s.beam(tone(c, 9), joint, Vec3::new(p.x, lo + h, p.y), 0.1 * r);
    }
    s.post(
        [226, 186, 82],
        p,
        &[
            (0.1, lo + h - 0.3),
            (0.34, lo + h + 0.3),
            (0.1, lo + h + 0.7),
            (0., lo + h + 1.3),
        ],
        8,
    );
}

/// Al Kifl. There's a prophet in there. Everybody thinks he's theirs, and nobody's been rude about it, so he's everybody's.
pub(super) fn kifl(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 2.6;
    plain(s, [90., 84.], 2.6, |p| {
        mix([214, 198, 168], [196, 176, 142], 0.5 + 0.7 * slow(p, 0.05))
    });
    let c = BRICK;
    s.block(c, [0., -8., 20., 18.], y - 1., y + 8.);
    s.block(tone(c, 10), [0., -8., 20.6, 18.6], y + 7.6, y + 8.4);
    // Ten rings of little niches, each smaller than the last.
    for i in 0..8 {
        let t = i as f32 / 8.;
        let r = 5.6 * (1. - t) + 0.5;
        let lo = y + 8.3 + 9. * t;
        let p = Vec2::new(0., -8.);
        s.post(
            tone(c, if i % 2 == 0 { 12 } else { -6 }),
            p,
            &[(r, lo), (r + 0.25, lo + 0.9), (0.86 * r, lo + 1.15)],
            16,
        );
    }
    s.post(
        [226, 186, 82],
        Vec2::new(0., -8.),
        &[(0.3, y + 17.2), (0.1, y + 17.8), (0., y + 18.6)],
        8,
    );
    for (x, w) in [(-6., 3.), (0., 4.), (6., 3.)] {
        arch(s, SHADE, Vec3::new(x, y, 1.04), Vec2::Y, [w, 5.6]);
    }
    // The minaret used to have a mosque. Then it lost it.
    tower(s, tone(c, 5), Vec2::new(26., 6.), [y - 0.6, 24.6], 2.3, 0.);
    s.block(c, [26., 6., 6., 6.], y - 1., y + 3.6);
    // The market. It's a street with a roof, so it's always evening.
    for (x, z, l, w) in [(-34., 0., 6.2, 92.), (8., 34., 80., 5.6)] {
        for k in [-1., 1.] {
            let row = if l > w {
                [x, z + k * 4.6, l, 3.6]
            } else {
                [x + k * 4.9, z, 3.6, w]
            };
            s.block(tone(c, -7), row, y - 1., y + 4.6);
        }
        s.block([82, 66, 54], [x, z, l, w], y - 0.3, y + 0.1);
        let n = (l.max(w) / 6.) as usize;
        for i in 0..n {
            let u = -0.5 * l.max(w) + 6. * (i as f32 + 0.5);
            let at = if l > w { [x + u, z] } else { [x, z + u] };
            s.block(tone(c, 4), [at[0], at[1], 6.02, 6.02], y + 4.2, y + 5.2);
            s.dome_on(tone(c, 12), at, y + 5.1, 2.7, 1.9);
        }
    }
    let walls: [[f32; 4]; 3] = [
        [0., -36., 62., 5.],
        [44., -14., 5., 48.],
        [-24., -18., 5., 40.],
    ];
    for w in walls {
        s.block(tone(c, -4), w, y - 1., y + 5.4);
    }
    for i in 0..7 {
        arch(
            s,
            SHADE,
            Vec3::new(-18. + 9. * i as f32, y, -33.46),
            Vec2::Y,
            [4., 4.4],
        );
    }
    if now {
        for x in [-1., 1.] {
            tower(
                s,
                [126, 166, 182],
                Vec2::new(38. * x, -44.),
                [y - 0.6, 22.],
                1.5,
                0.,
            );
        }
        s.block([116, 158, 176], [0., 28., 11., 3.], y - 1., y + 9.);
        arch(s, SHADE, Vec3::new(0., y, 26.46), -Vec2::Y, [4.6, 6.8]);
    }
    crowd(s, if now { 34 } else { 22 }, [6., 14., 46., 18.], y);
    for i in 0..s.steps(24, 18, 8) {
        let p = Vec2::new(
            -66. + 130. * odd(i + 20),
            if i % 2 == 0 {
                50. + 12. * odd(i)
            } else {
                -52. - 8. * odd(i)
            },
        );
        palm(s, p, y - 0.4, 8. + 3. * odd(i));
    }
}

/// The Hunchback of Mosul. It's a minaret and it leaned over hundreds of years ago to have a look at something. It fell
/// down because somebody was horrible. Then everybody put it back, and they put the lean back too.
pub(super) fn hadba(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 2.4;
    plain(s, [96., 90.], 2.4, |p| {
        let pave = mix([222, 210, 188], [206, 192, 168], 0.5 + 0.7 * slow(p, 0.06));
        if now && p.x.abs() > 34. && p.y.abs() < 40. {
            [132, 156, 96]
        } else {
            pave
        }
    });
    let c: Colour = [202, 162, 116];
    let p = Vec2::new(0., -30.);
    s.taper(tone(c, 6), [p.x, p.y, 9., 9.], y - 1., y + 15., [8.4, 8.4]);
    for (out, at) in [
        (Vec2::Y, Vec2::new(0., 4.5)),
        (-Vec2::Y, Vec2::new(0., -4.5)),
        (Vec2::X, Vec2::new(4.5, 0.)),
        (-Vec2::X, Vec2::new(-4.5, 0.)),
    ] {
        arch(
            s,
            tone(c, -46),
            Vec3::new(p.x + at.x, y + 1., p.y + at.y),
            out,
            [4.4, 11.],
        );
    }
    tower(s, c, p, [y + 15., 30.], 3.5, 2.5);
    if s.near() {
        for i in 0..7 {
            // Every ring's a different pattern.
            let t = (i as f32 + 0.5) / 7.;
            let over = 2.5 * (1. - (1. - t) * (1. - t));
            let r = 3.5 * (1. - 0.16 * t) + 0.16;
            let lo = y + 15.6 + 24. * t;
            s.post(
                [226, 190, 146],
                p + Vec2::new(over, 0.),
                &[(r, lo - 0.3), (r, lo + 0.2)],
                14,
            );
        }
    }
    // The mosque. It's got a green hat.
    let grey: Colour = [216, 206, 188];
    s.block(grey, [0., 26., 54., 18.], y - 1., y + 8.);
    s.block(tone(grey, 10), [0., 26., 54.8, 18.8], y + 7.6, y + 8.5);
    s.block(tone(grey, -8), [0., 26., 12.6, 12.6], y + 8.4, y + 12.);
    let green: Colour = if now {
        [102, 146, 126]
    } else {
        [172, 158, 132]
    };
    if now {
        s.dome_on(green, [0., 26.], y + 12., 6., 6.);
        for i in 0..s.steps(12, 12, 0) {
            let a = Vec2::from_angle(TAU * i as f32 / 12.) * 6.06;
            let b = 0.66 * a;
            s.beam(
                tone(green, 14),
                Vec3::new(a.x, y + 12., 26. + a.y),
                Vec3::new(b.x, y + 16.4, 26. + b.y),
                0.3,
            );
        }
    } else {
        cone(s, green, Vec2::new(0., 26.), [y + 12., 9.], 6.);
    }
    for i in 0..9 {
        let x = -24. + 6. * i as f32;
        arch(s, SHADE, Vec3::new(x, y, 16.96), -Vec2::Y, [3.6, 5.6]);
    }
    for (x, l) in [(-44., 4.), (44., 4.)] {
        s.block(tone(grey, -10), [x, 0., l, 82.], y - 1., y + 4.);
    }
    s.block(tone(grey, -10), [0., -44., 92., 4.], y - 1., y + 4.);
    crowd(s, if now { 30 } else { 20 }, [4., -4., 56., 28.], y);
    for i in 0..if now { 12 } else { 5 } {
        let x = if i % 2 == 0 { -38. } else { 38. };
        let p = Vec2::new(x, -32. + 6. * i as f32);
        if now {
            palm(s, p, y, 6. + odd(i))
        } else {
            bush(s, p, y, 5. + odd(i), i)
        }
    }
}

/// Lalish. You have to go once. You take your shoes off at the bottom, and you don't step on the doorstep, and you can tie
/// a knot for a wish, but you've got to undo somebody else's first. So everybody gets theirs.
pub(super) fn lalish(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let high = move |p: Vec2| {
        let side = ease(126., 98., p.x.abs()) * ease(106., 82., p.y.abs());
        let hill = 34. * ease(-22., -92., p.y) + 22. * ease(40., 92., p.y);
        LOW + side * (3. + hill * (0.9 + 0.2 * slow(p, 0.04)) + 0.3 * slow(p, 0.08))
    };
    ground(s, half, [110, 94], high, |p, _, _| {
        if p.x.abs() < 52. && p.y.abs() < 19. {
            return [222, 212, 190];
        }
        let grass = mix([126, 146, 82], [156, 156, 102], 0.5 + 0.8 * slow(p, 0.05));
        mix(grass, [176, 162, 136], ease(0.62, 0.9, 0.5 + slow(p, 0.06)))
    });
    let y = LOW + 3.;
    let c: Colour = [222, 206, 172];
    s.block(c, [26., -6., 42., 24.], y - 1., y + 7.);
    s.block(tone(c, 9), [26., -6., 42.6, 24.6], y + 6.6, y + 7.5);
    for (x, z, r, h) in [
        (24., -11., 4., 12.),
        (34., -11., 4.4, 13.6),
        (42., -2., 2.6, 7.),
    ] {
        let p = Vec2::new(x, z);
        s.block(tone(c, -7), [x, z, 2.2 * r, 2.2 * r], y + 7.4, y + 9.4);
        cone(s, tone(c, 8), p, [y + 9.3, h], r);
    }
    // The yard, and the door with the black snake by it. It stopped up a hole in a boat. Everybody's very grateful.
    for (x, z, l, w) in [(-16., -15., 42., 5.), (-16., 15., 42., 5.)] {
        s.block(tone(c, -5), [x, z, l, w], y - 1., y + 4.6);
    }
    for i in 0..6 {
        let x = -33. + 6.8 * i as f32;
        arch(s, SHADE, Vec3::new(x, y, -12.46), Vec2::Y, [4., 3.8]);
        arch(s, SHADE, Vec3::new(x, y, 12.46), -Vec2::Y, [4., 3.8]);
    }
    arch(s, SHADE, Vec3::new(4.96, y, -4.), -Vec2::X, [2.6, 4.2]);
    if s.near() {
        for i in 0..8 {
            let t = i as f32;
            let at = |i: f32| Vec3::new(4.84, y + 0.3 + 0.36 * i, -1.6 + 0.16 * (1.7 * i).sin());
            s.beam([32, 30, 32], at(t), at(t + 1.), 0.22);
        }
    }
    for (i, (x, z)) in [
        (-70., -40.),
        (-46., -46.),
        (66., -34.),
        (-60., 52.),
        (28., 54.),
        (62., 44.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p);
        if !now && i % 2 == 1 {
            continue;
        }
        s.block(c, [x, z, 7., 7.], y - 3., y + 4.);
        cone(s, tone(c, 8), p, [y + 3.9, 7.], 2.9);
        arch(
            s,
            SHADE,
            Vec3::new(x, y + 0.4, z + 3.54),
            Vec2::Y,
            [1.5, 2.6],
        );
    }
    for (x, z) in [(-20., -3.), (-8., 5.), (-28., 5.)] {
        bush(s, Vec2::new(x, z), y, 7., x as usize % 5);
    }
    crowd(s, if now { 30 } else { 18 }, [-16., 0., 36., 20.], y);
    crowd(s, 6, [-54., 0., 10., 10.], high(Vec2::new(-54., 0.)));
    for i in 0..s.steps(90, 56, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(104., 88.) * (0.5 + 0.5 * odd(i));
        if p.y.abs() > 26. && p.y.abs() < 84. {
            bush(s, p, high(p), 4.6 + 2.4 * odd(i), i);
        }
    }
    let p = Vec2::new(8., -66.);
    bush(s, p, high(p), 12., 1);
}

/// Wadi al-Salam. It means the Valley of Peace. It's the biggest graveyard there is, and it's very quiet, and somebody's
/// always just put some flowers down.
pub(super) fn salam(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 2.4;
    let lane = |p: Vec2| p.x.abs() < 4. || (p.y - 6.).abs() < 3.;
    plain(s, [130., 116.], 2.4, |p| {
        if lane(p) { [196, 184, 164] } else { dust(p) }
    });
    let n = s.steps(900, 420, 120);
    let side = (n as f32).sqrt().ceil();
    for i in 0..n {
        let cell = Vec2::new((i as f32) % side, (i as f32 / side).floor()) / side;
        let p = (cell - 0.5) * Vec2::new(188., 164.) + 1.4 * Vec2::new(odd(i), odd(i + 500));
        if lane(p) || p.length() > 104. {
            continue;
        }
        let c: Colour = tone(
            [[206, 182, 142], [222, 210, 186], [186, 162, 126]][i % 3],
            (18. * odd(i + 9)) as i32 - 9,
        );
        match i % 9 {
            0 => {
                // A tall one.
                s.block(c, [p.x, p.y, 1.6, 1.6], y - 0.4, y + 1.6 + 2. * odd(i));
            }
            1 if now => {
                s.block(c, [p.x, p.y, 2.2, 1.4], y - 0.4, y + 1.);
                s.block(WHITE, [p.x, p.y - 0.5, 1.1, 0.2], y + 0.9, y + 2.2);
            }
            _ => s.block(c, [p.x, p.y, 2.3, 1.3], y - 0.4, y + 0.6 + 0.5 * odd(i + 3)),
        }
    }
    // Family rooms. Some of them have got a blue dome, and some of them have got stairs going down.
    for i in 0..26 {
        let p = Vec2::new(-82. + 164. * odd(i + 31), -70. + 140. * odd(i + 131));
        if p.x.abs() < 9. || (p.y - 6.).abs() < 8. || p.length() > 98. {
            continue;
        }
        let c = tone(BRICK, (20. * odd(i)) as i32 - 8);
        let h = 4. + odd(i);
        s.block(c, [p.x, p.y, 5.6, 5.6], y - 0.5, y + h);
        arch(s, SHADE, Vec3::new(p.x, y, p.y + 2.84), Vec2::Y, [1.6, 2.7]);
        let blue: Colour = [[72, 142, 166], [92, 156, 126], [206, 180, 138]][i % 3];
        s.dome_on(
            if now { blue } else { tone(BRICK, 8) },
            [p.x, p.y],
            y + h - 0.1,
            2.4,
            2.5,
        );
    }
    crowd(s, 22, [0., 30., 5., 90.], y);
    let all: Vec<_> = (0..9)
        .map(|i| (-50. + 11. * i as f32, 6.6 - odd(i)))
        .collect();
    folk(s, &all, y);
    let p = Vec2::new(12., 14.);
    tower(s, [202, 176, 132], p, [y - 0.5, 15.], 1.3, 0.);
    for i in 0..s.steps(14, 10, 5) {
        let p = Vec2::new(if i % 2 == 0 { -6. } else { 6. }, -82. + 12. * i as f32);
        palm(s, p, y, 5.4 + odd(i));
    }
}
