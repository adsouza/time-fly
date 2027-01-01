//! A fort and two monasteries. They've all got a wall, and it's always for the same reason.
use super::*;

/// The fort at Nakhl, in the very middle of Sinai, for people walking to Mecca. The gate's at `+z`.
pub(super) fn nakhl(s: &mut Site) {
    let whole = s.phase == Some("caravan");
    let high = |p: Vec2| LOW + 0.2 + 0.3 * slow(p, 0.05);
    ground(s, [112., 104.], [70, 64], high, |p, _, _| {
        mix([216, 196, 156], [186, 166, 130], 0.5 + 0.6 * slow(p, 0.05))
    });
    let y = LOW + 0.3;
    let c: Colour = if whole {
        [226, 202, 156]
    } else {
        [202, 176, 136]
    };
    if whole {
        yard(s, c, [0., 0., 44., 44.], 2., 4.4, [y - 0.4, y + 9.]);
        s.block(c, [0., 21., 4.4, 2.], y + 4.4, y + 10.);
        s.teeth(tone(c, 6), [0., 0., 44., 44.], y + 9., 1.);
        for (i, (x, z)) in [(-22., -22.), (22., -22.), (22., 22.), (-22., 22.)]
            .into_iter()
            .enumerate()
        {
            let p = Vec2::new(x, z);
            s.post(c, p, &[(4.4, y - 0.5), (4., y + 10.5)], 8);
            s.post(
                tone(c, 6 + i as i32),
                p,
                &[(4.3, y + 10.5), (4.3, y + 11.4)],
                8,
            );
        }
        yard(
            s,
            tone(c, -12),
            [0., 0., 39., 39.],
            7.,
            8.,
            [y - 0.3, y + 4.6],
        );
        for i in 0..5 {
            let x = -12. + 6. * i as f32;
            s.patch(
                DARK,
                Vec3::new(x, y, -12.48),
                Vec2::Y,
                [-0.8, 0.8],
                [0., 2.4],
            );
        }
    } else {
        // The army that was in it blew it up, so that the next army couldn't be.
        for (i, at) in [
            [-21., 0., 2., 40.],
            [0., -21., 40., 2.],
            [21., -6., 2., 26.],
            [-13., 21., 16., 2.],
        ]
        .into_iter()
        .enumerate()
        {
            s.broken(c, at, y - 0.2, 1.6 + 1.3 * odd(i));
        }
        for (i, (x, z)) in [(-22., -22.), (22., -22.), (-22., 22.)]
            .into_iter()
            .enumerate()
        {
            s.post(
                c,
                Vec2::new(x, z),
                &[(4.4, y - 0.5), (3.9, y + 2. + 3. * odd(i + 4))],
                8,
            );
        }
        for i in 0..s.steps(40, 24, 10) {
            let p = Vec2::from_angle(TAU * odd(i)) * (8. + 20. * odd(i + 60));
            s.boulder(
                tone(c, (20. * odd(i + 20)) as i32 - 14),
                p,
                y - 0.2,
                0.5 + 1.1 * odd(i + 120),
            );
        }
    }
    for i in 0..3 {
        let at = [38., -18. + 15. * i as f32, 15., 11.];
        yard(s, tone(c, 8), at, 1.1, 0., [y - 0.3, y + 1.2]);
        let floor: Colour = if whole { WATER } else { [196, 176, 142] };
        s.block(floor, [at[0], at[1], 12.8, 8.8], y - 0.3, y + 0.7);
    }
    if !whole {
        s.block([236, 226, 206], [-34., 32., 9., 6.], y - 0.3, y + 3.2);
        s.patch(
            DARK,
            Vec3::new(-34., y, 35.02),
            Vec2::Y,
            [-0.6, 0.6],
            [0., 2.],
        );
        // Three policemen, a corporal, and the man who lives here.
        folk(
            s,
            &[
                (-30., 38.),
                (-31.4, 38.4),
                (-32.8, 38.2),
                (-28., 39.),
                (-36., 40.),
            ],
            y,
        );
        return;
    }
    for i in 0..9 {
        let p = Vec2::new(-46. + 6. * i as f32, 34. + 3. * (0.9 * i as f32).sin());
        camel(s, p, 0.05, high(p));
        folk(s, &[(p.x, p.y + 1.8)], high(p));
    }
    for (i, (x, z)) in [
        (-40., 50.),
        (-30., 54.),
        (-18., 51.),
        (20., 50.),
        (32., 52.),
    ]
    .into_iter()
    .enumerate()
    {
        let t = [[226, 218, 196], [176, 82, 62], [92, 122, 142]][i % 3];
        s.post(
            t,
            Vec2::new(x, z),
            &[(3., y - 0.1), (2.8, y + 1.8), (0., y + 3.9)],
            8,
        );
    }
    // One man and two camels, pulling up water all day. He's the Sultan's. It's a good job and it never stops.
    camel(s, Vec2::new(28., 20.), 1.6, y);
    camel(s, Vec2::new(25., 20.), 1.6, y);
    folk(s, &[(26.4, 22.), (30., 24.)], y);
}

/// The monastery of Saint Anthony, at the bottom of a mountain. The mountain's at `-z`.
pub(super) fn anthony(s: &mut Site) {
    let phase = s.phase.unwrap_or("swept");
    let high = |p: Vec2| {
        let hill = 46. * ease(-56., -104., p.y) * (0.8 + 0.25 * slow(p, 0.05));
        LOW + 0.3 + hill + 0.3 * slow(p, 0.08)
    };
    ground(s, [124., 124.], [88, 88], high, |p, _, steep| {
        let green =
            ease(14., 20., p.x) * ease(50., 46., p.x) * ease(-34., -28., p.y) * ease(38., 32., p.y);
        let rock = mix([206, 172, 132], [162, 126, 96], 1.6 * steep);
        mix(
            mix(sandy(p), rock, ease(-46., -60., p.y)),
            [122, 142, 82],
            green,
        )
    });
    let y = LOW + 0.5;
    let c: Colour = [226, 198, 156];
    let door = if phase == "swept" { 5. } else { 0. };
    yard(s, c, [0., 0., 110., 84.], 2., door, [y - 0.6, y + 9.]);
    if phase == "swept" {
        for d in [-1., 1.] {
            s.block(c, [5. * d, 42., 5., 5.], y - 0.5, y + 14.);
            cupola(s, c, Vec2::new(5. * d, 42.), y + 14., 2.);
        }
        s.block(c, [0., 42., 5., 3.], y + 5., y + 9.6);
    } else {
        // There isn't a door. You shout, and they let down a basket, and up you come, like shopping.
        s.block(c, [0., 40.6, 6., 5.], y + 8.6, y + 12.);
        s.rod(
            OAK,
            Vec3::new(0., y + 11.4, 42.),
            Vec3::new(0., y + 11.4, 45.4),
            0.16,
        );
        let down = if phase == "basket" { 4.6 } else { 9. };
        s.block([92, 76, 56], [0., 45., 0.1, 0.1], y + down, y + 11.4);
        s.post(
            [172, 132, 82],
            Vec2::new(0., 45.),
            &[(0.5, y + down - 1.), (0.75, y + down)],
            10,
        );
        if phase == "basket" {
            folk(s, &[(0., 45.)], y + down - 0.9);
            folk(s, &[(2., 47.), (3., 46.)], y);
        }
    }
    keep(s, c, Vec2::new(-14., -6.), y);
    for (i, (x, z, r)) in [
        (-30., 6., 2.6),
        (-30., 12.5, 2.6),
        (-22., 9., 3.2),
        (-40., -20., 2.4),
        (-33., -20., 2.4),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        s.block(
            tone(c, 8 - 3 * (i % 3) as i32),
            [x, z, 2.5 * r, 2.5 * r],
            y - 0.4,
            y + 5.,
        );
        cupola(s, [240, 228, 204], p, y + 5., r);
    }
    for i in 0..12 {
        let at = [-50. + 5. * i as f32, 30., 4.6, 7.];
        if phase == "basket" && i % 4 == 1 {
            s.rooms_left(tone(c, -10), at, [1, 1], 0.6, [y - 0.2, 1.4]);
        } else {
            s.block(
                tone(c, -6 - 4 * (i % 2)),
                at,
                y - 0.4,
                y + 3.6 + 0.3 * (i % 3) as f32,
            );
            s.patch(
                DARK,
                Vec3::new(at[0], y, 26.48),
                -Vec2::Y,
                [-0.5, 0.5],
                [0., 1.9],
            );
        }
    }
    for i in 0..s.steps(46, 30, 12) {
        let p = Vec2::new(18. + 30. * odd(i), -32. + 64. * odd(i + 90));
        if i % 3 == 0 {
            s.post(
                [92, 122, 66],
                p,
                &[(0.3, y - 0.2), (1.9, y + 1.9), (1.3, y + 3.4), (0., y + 4.)],
                7,
            );
        } else {
            palm(s, p, y, 8. + 5. * odd(i + 190));
        }
    }
    folk(s, &[(4., 10.), (6., 12.), (-20., 18.), (14., -6.)], y);
}

/// Somewhere to go when it all goes wrong: a tower with no door at the bottom, and a bridge you can pull up.
fn keep(s: &mut Site, c: Colour, p: Vec2, y: f32) {
    let c = tone(c, 4);
    s.taper(c, [p.x, p.y, 13., 12.], y - 0.5, y + 15., [12., 11.]);
    s.teeth(tone(c, 6), [p.x, p.y, 12., 11.], y + 15., 1.);
    cupola(s, [240, 228, 204], p, y + 15., 2.2);
    s.block(c, [p.x + 13., p.y, 4.4, 5.], y - 0.5, y + 6.2);
    s.block(OAK, [p.x + 8.5, p.y, 5.6, 1.5], y + 6.2, y + 6.5);
    s.patch(
        DARK,
        Vec3::new(p.x + 6.3, y + 6.5, p.y),
        Vec2::X,
        [-0.7, 0.7],
        [0., 2.2],
    );
    for d in [-1., 1.] {
        let [a, b] = [
            Vec3::new(p.x + 6.2, y + 10., p.y + 0.7 * d),
            Vec3::new(p.x + 10.8, y + 6.5, p.y + 0.7 * d),
        ];
        s.rod([92, 76, 56], a, b, 0.05);
    }
    for i in 0..s.steps(6, 4, 0) {
        let x = p.x - 4. + 4. * (i % 3) as f32;
        let at = Vec3::new(x, y + 7.4 + 3.6 * (i / 3) as f32, p.y + 5.92);
        s.patch(DARK, at, Vec2::Y, [-0.14, 0.14], [0., 1.3]);
    }
}

/// Saint Bishoi's, in Wadi Natrun, where there's nothing but salt. The gate's at `+z`.
pub(super) fn bishoi(s: &mut Site) {
    let old = s.phase == Some("bridge");
    let high = |p: Vec2| LOW + 0.2 + 0.3 * slow(p, 0.06);
    ground(s, [104., 92.], [70, 62], high, |p, _, _| {
        let salt = ease(0.2, 0.7, slow(p + Vec2::new(40., 12.), 0.045));
        mix(
            sandy(p),
            if old { [236, 232, 220] } else { [142, 146, 92] },
            0.7 * salt,
        )
    });
    let y = LOW + 0.3;
    let c: Colour = if old {
        [216, 186, 142]
    } else {
        [232, 206, 164]
    };
    yard(s, c, [0., 0., 92., 72.], 2.2, 3., [y - 0.5, y + 10.]);
    s.block(c, [0., 35., 9., 6.], y + 4., y + 12.);
    keep(s, c, Vec2::new(-20., 18.), y);
    // The church is four churches, really. They kept needing one more.
    for (x, z, l, w, h) in [
        (8., -10., 30., 18., 7.),
        (-4., -24., 14., 9., 5.4),
        (18., -25., 16., 9., 5.4),
    ] {
        s.block(tone(c, 6), [x, z, l, w], y - 0.4, y + h);
        s.ridged(tone(c, 10), [x, z, l, 0.5 * w], y + h, 0.16 * w);
    }
    for (x, z, r, h) in [
        (-2., -10., 3.6, 7.2),
        (18., -10., 2.8, 7.2),
        (-4., -24., 2.6, 5.6),
        (18., -25., 2.6, 5.6),
    ] {
        cupola(s, [242, 230, 206], Vec2::new(x, z), y + h, r);
    }
    for i in 0..13 {
        let x = -40. + 6.2 * i as f32;
        s.block(tone(c, -10), [x, -31., 5.8, 6.], y - 0.4, y + 3.6);
        s.patch(
            DARK,
            Vec3::new(x, y, -27.98),
            Vec2::Y,
            [-0.5, 0.5],
            [0., 1.9],
        );
    }
    let well = Vec2::new(14., 18.);
    s.post(tone(c, 12), well, &[(1.7, y - 0.2), (1.7, y + 1.)], 12);
    s.post(DARK, well, &[(1.2, y + 0.9), (1.2, y + 1.04)], 12);
    for i in 0..s.steps(20, 14, 6) {
        let p = Vec2::new(20. + 20. * odd(i), 6. + 24. * odd(i + 33));
        if p.distance(well) > 4. {
            palm(s, p, y, 7. + 4. * odd(i + 66));
        }
    }
    if old {
        folk(s, &[(-8.6, 18.), (-7.4, 20.), (13., 15.), (2., 6.)], y);
    } else {
        for d in [-1., 1.] {
            let p = Vec2::new(8. * d, 40.);
            s.taper(c, [p.x, p.y, 4.4, 4.4], y - 0.4, y + 19., [3.4, 3.4]);
            cupola(s, c, p, y + 19., 1.7);
        }
        folk(
            s,
            &[
                (0., 44.),
                (2., 45.),
                (13., 15.),
                (12., 16.),
                (-2., 42.),
                (5., 8.),
            ],
            y,
        );
    }
}
