//! Four lots of rock. One's only got a stripe on it, and it's the most important one.
use super::*;

/// The quarry at Dababiya. The face looks along `+z`, and the stripe's near the bottom.
pub(super) fn stripe(s: &mut Site) {
    let found = s.phase == Some("found");
    let back = |x: f32| -8. - 7. * (0.03 * x).cos() + 1.4 * (0.21 * x).sin();
    let high = |p: Vec2| LOW + 0.4 + 9.6 * ease(-5., -6.5, p.y - back(p.x)) + 0.4 * slow(p, 0.1);
    ground(s, [84., 64.], [84, 64], high, |p, _, _| {
        mix([206, 186, 152], [176, 160, 136], 0.5 + 0.6 * slow(p, 0.09))
    });
    let y = LOW + 0.6;
    let grey: Colour = [162, 156, 140];
    let dark: Colour = [74, 68, 66];
    let pink: Colour = [216, 166, 142];
    let layers: [(Colour, f32, f32); 9] = [
        (grey, -0.6, 1.2),
        (dark, 1.2, 1.9),
        (tone(grey, 8), 1.9, 5.),
        (pink, 5., 5.24),
        (grey, 5.24, 7.2),
        (pink, 7.2, 7.4),
        (tone(grey, 12), 7.4, 8.6),
        (pink, 8.6, 8.8),
        (tone(grey, 20), 8.8, 10.2),
    ];
    for i in 0..18 {
        let x = -51. + 6. * i as f32;
        for (k, (c, lo, hi)) in layers.into_iter().enumerate() {
            let z = back(x) - 0.24 * lo.max(0.) + 0.5 * odd(3 * i + k) - 3.;
            s.block(c, [x, z, 6.02, 6.], y + lo, y + hi);
        }
    }
    for i in 0..s.steps(36, 22, 8) {
        let x = -48. + 96. * odd(i);
        let p = Vec2::new(x, back(x) + 2. + 6. * odd(i + 50));
        s.boulder(
            tone(grey, (30. * odd(i + 90)) as i32 - 15),
            p,
            y - 0.2,
            0.3 + 0.6 * odd(i + 130),
        );
    }
    if found {
        // It's a little metal label. It says: here.
        let z = back(3.) + 0.5;
        s.block([222, 212, 142], [3., z, 0.5, 0.2], y + 1.2, y + 1.5);
        folk(
            s,
            &[
                (2., z + 1.4),
                (4., z + 1.2),
                (5., z + 2.4),
                (-4., 4.),
                (-5.4, 4.6),
            ],
            y,
        );
        for x in [-9., -15.] {
            tent(s, [226, 222, 206], Vec2::new(x, 14.), y);
        }
    } else {
        // He's come for some clay, for a pot. He's got the end of an age in his bucket.
        folk(s, &[(-6., back(-6.) + 2.)], y);
        s.post(
            [156, 96, 66],
            Vec2::new(-4.8, back(-5.) + 2.),
            &[(0.3, y), (0.46, y + 0.4), (0.3, y + 0.7)],
            8,
        );
    }
}

/// A tall lump of sandstone, standing up with its neighbours.
fn pillar(s: &mut Site, p: Vec2, lo: f32, [r, h]: [f32; 2], i: usize) {
    let c: Colour = [196, 128, 88];
    let mut ring = vec![(1.5 * r, lo - 1.), (1.2 * r, lo + 0.1 * h)];
    for k in 1..8 {
        let wide = r * (1.04 - 0.05 * k as f32 + 0.1 * (odd(i + 7 * k) - 0.5));
        ring.push((wide, lo + 0.118 * k as f32 * h));
    }
    ring.push((0.4 * r, lo + 0.97 * h));
    ring.push((0., lo + h));
    s.post(tone(c, 8 * (i % 3) as i32 - 8), p, &ring, 9);
    for k in 0..3 {
        // Stripes, going round. It was sand once, and it was put down a bit at a time.
        let at = lo + h * (0.24 + 0.22 * k as f32);
        s.post(
            tone(c, -26),
            p,
            &[(1.06 * r, at), (1.06 * r, at + 0.014 * h)],
            9,
        );
    }
}

/// Abuna Yemata Guh: a church with its front door on the wrong side of a cliff. The ledge looks along `+z`.
pub(super) fn yemata(s: &mut Site) {
    let phase = s.phase.unwrap_or("visit");
    let high = |p: Vec2| LOW + 0.4 + 26. * ease(62., 10., p.length()) + 1.2 * slow(p, 0.07);
    ground(s, [136., 130.], [80, 76], high, |p, _, steep| {
        let c = mix([196, 146, 102], [142, 142, 86], 0.5 + 0.8 * slow(p, 0.06));
        mix(c, [186, 122, 84], steep - 0.3)
    });
    let g = high(Vec2::ZERO);
    for (i, (x, z, r, h)) in [
        (0., -6., 14., 78.),
        (-24., -10., 11., 66.),
        (22., -12., 10., 88.),
        (40., -20., 8., 60.),
        (-42., -18., 8., 52.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        pillar(s, p, high(p) - 1., [r, h], i);
    }
    let c: Colour = [196, 122, 80];
    let y = g + 52.;
    // That's the path. It's as wide as you are. People carry their babies along it, to be christened.
    s.block(c, [0.5, 6.4, 20., 4.6], y - 1.3, y);
    s.taper(
        tone(c, -18),
        [0.5, 4.4, 12., 1.4],
        y - 6.,
        y - 1.2,
        [17., 5.],
    );
    s.block(c, [-14., -2., 14., 4.], y - 1.7, y - 0.4);
    if phase != "quiet" {
        s.block(DARK, [2., 7.6, 2.6, 0.5], y, y + 2.5);
        s.block([236, 222, 192], [2., 7.8, 3.4, 0.3], y + 2.5, y + 2.9);
        s.block(OAK, [-9., 4., 4.4, 1.], y - 0.1, y + 0.16);
        for i in 0..s.steps(30, 15, 0) {
            s.block(
                tone(c, -40),
                [-19. + 0.16 * (i % 2) as f32, 1.4, 0.5, 0.5],
                y - 42. + 1.4 * i as f32,
                y - 41.7 + 1.4 * i as f32,
            );
        }
        folk(s, &[(5., 7.8)], y);
    }
    if phase == "visit" {
        // He's taken his shoes off. They all have. He's looking at the wall and not at the other thing.
        folk(s, &[(8., 7.6), (-4., 7.2)], y);
        for (x, z) in [(-2., 62.), (0., 64.), (4., 61.)] {
            folk(s, &[(x, z)], high(Vec2::new(x, z)));
        }
    }
    wood(s, [130., 124.], 70, 5., high, |p| p.length() < 46.);
}

/// A great bald granite hill.
fn bald(p: Vec2, at: [f32; 2], half: [f32; 2], h: f32) -> f32 {
    let d = ((p - Vec2::from(at)) / Vec2::from(half)).length_squared();
    h * (1. - d).max(0.).powf(0.6)
}

/// The most rock within a step of here, so that the foot of a hill is rock too and hasn't got grass teeth.
fn foot(rock: &impl Fn(Vec2) -> f32, p: Vec2) -> f32 {
    [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
        .iter()
        .map(|d| rock(p + 2.2 * *d))
        .fold(rock(p), f32::max)
}

/// Idanre: a town on the top, between the hills, with a great many steps up to it. The steps come up at `+z`.
pub(super) fn idanre(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let rock = |p: Vec2| {
        bald(p, [-74., -40.], [56., 44.], 62.)
            .max(bald(p, [70., -46.], [60., 42.], 74.))
            .max(bald(p, [-86., 44.], [42., 36.], 34.))
            .max(bald(p, [84., 40.], [40., 38.], 40.))
    };
    let high = |p: Vec2| LOW + 0.4 + 30. * ease(104., 50., p.y) + rock(p) + 0.5 * slow(p, 0.08);
    ground(s, [250., 220.], [116, 102], high, |p, _, _| {
        if foot(&rock, p) > 0.5 {
            mix(
                [126, 118, 112],
                [92, 88, 86],
                0.5 + 0.7 * slow(p * Vec2::new(1., 0.3), 0.1),
            )
        } else {
            mix([146, 112, 76], LEAF, 0.4 + 0.9 * slow(p, 0.06))
        }
    });
    let rise = |z: f32| high(Vec2::new(0., z));
    for i in 0..s.steps(68, 34, 17) {
        let k = 68 / s.steps(68, 34, 17);
        let z = 102. - 0.8 * (i * k) as f32;
        s.block(
            [176, 170, 160],
            [0., z, 3., 0.8 * k as f32],
            rise(z) - 1.4,
            rise(z) + 0.3,
        );
    }
    let y = LOW + 30.4;
    let lived = phase != "quiet";
    let wall: Colour = [176, 126, 88];
    let roof: Colour = if phase == "town" {
        THATCH
    } else {
        [156, 102, 76]
    };
    for i in 0..26 {
        let p = Vec2::new(
            -34. + 11.4 * (i % 7) as f32,
            30. - 14. * (i / 7) as f32 + 3. * odd(i),
        );
        if p.x.abs() < 6. || (p - Vec2::new(0., -18.)).length() < 21. {
            continue;
        }
        let v = high(p);
        let at = [p.x, p.y, 7., 5.4];
        if lived || i % 4 == 0 {
            s.block(
                tone(wall, (16. * odd(i + 9)) as i32 - 8),
                at,
                v - 1.,
                v + 2.7,
            );
            s.ridged(roof, [p.x, p.y, 8.4, 7.], v + 2.6, 2.2);
            s.patch(
                DARK,
                Vec3::new(p.x, v, p.y + 2.72),
                Vec2::Y,
                [-0.5, 0.5],
                [0., 1.9],
            );
        } else {
            s.broken(wall, at, v - 0.3, 1.2);
        }
    }
    // The palace. There's a door for the king, and a door for the queen, and a door for you.
    for (x, z, l, w) in [
        (0., -28., 26., 5.),
        (-11., -18., 5., 15.),
        (11., -18., 5., 15.),
    ] {
        s.block(tone(wall, 10), [x, z, l, w], y - 1.4, y + 3.2);
        s.ridged(roof, [x, z, l + 2., w + 2.], y + 3.1, 2.4);
    }
    for x in [-5., 0., 5.] {
        s.post(
            [116, 66, 48],
            Vec2::new(x, -24.6),
            &[(0.4, y - 1.), (0.34, y + 3.2)],
            8,
        );
        s.patch(
            DARK,
            Vec3::new(x + 1.4, y, -25.48),
            Vec2::Y,
            [-0.6, 0.6],
            [0., 2.2],
        );
    }
    if phase == "school" {
        s.block([226, 206, 172], [20., 22., 15., 6.], y - 1.4, y + 3.4);
        s.ridged([166, 86, 66], [20., 22., 17., 8.], y + 3.3, 2.6);
        folk(
            s,
            &[
                (14., 27.),
                (15.4, 27.4),
                (17., 27.),
                (18.4, 27.6),
                (20., 27.),
            ],
            y,
        );
    }
    wood(s, [240., 210.], 120, 11., high, |p| {
        rock(p) > 0.5 || p.x.abs() < 42. && p.y < 104.
    });
    if lived {
        folk(s, &[(0., -14.), (2., -12.), (-4., -16.), (3., 20.)], y);
        folk(s, &[(0., 74.)], rise(74.) + 0.2);
    } else {
        folk(s, &[(0., 46.), (1., 44.)], rise(46.) + 0.2);
    }
}

/// Kwiambana: a hill with two tops and a wall all round it. The gate's at `+z`.
pub(super) fn kwiambana(s: &mut Site) {
    let lived = s.phase == Some("town");
    let rock =
        |p: Vec2| bald(p, [-22., -14.], [38., 32.], 40.).max(bald(p, [26., -18.], [34., 30.], 32.));
    let oval = |p: Vec2| (p / Vec2::new(86., 70.)).length();
    let gate = |p: Vec2| {
        if p.y > 0. {
            ease(5., 8., p.x.abs())
        } else {
            1.
        }
    };
    let high = |p: Vec2| {
        let bank = 4. * (1. - (oval(p) - 1.).abs() / 0.07).max(0.) * gate(p);
        let ditch = 2.6 * (1. - (oval(p) - 1.14).abs() / 0.08).max(0.) * gate(p);
        LOW + 3.2 + rock(p) + bank - ditch + 0.3 * slow(p, 0.07)
    };
    ground(s, [220., 184.], [120, 100], high, |p, _, _| {
        if foot(&rock, p) > 0.5 {
            mix([162, 138, 122], [116, 104, 98], 0.5 + 0.7 * slow(p, 0.09))
        } else if oval(p) < 1.2 && oval(p) > 0.93 {
            [182, 122, 80]
        } else {
            mix([186, 146, 92], [142, 146, 82], 0.5 + 0.8 * slow(p, 0.05))
        }
    });
    let n = s.steps(64, 64, 32);
    for i in 0..n {
        let on = |i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(86., 70.);
        let (a, b) = (on(i), on(i + 1));
        let m = 0.5 * (a + b);
        if m.y > 0. && m.x.abs() < 7. || !lived && i % 7 == 2 {
            continue;
        }
        let y = high(m);
        let tall = if lived { 2.6 } else { 0.8 + 1.2 * odd(i) };
        s.beam(
            [156, 128, 104],
            Vec3::new(a.x, y, a.y),
            Vec3::new(b.x, y + 0.02, b.y),
            1.2,
        );
        s.beam(
            [176, 134, 98],
            Vec3::new(a.x, y + 0.5 * tall, a.y),
            Vec3::new(b.x, y + 0.5 * tall + 0.02, b.y),
            tall,
        );
    }
    for i in 0..30 {
        let p = Vec2::from_angle(TAU * (0.03 + 0.033 * i as f32))
            * Vec2::new(64. + 10. * odd(i), 48. + 9. * odd(i + 40));
        if rock(p) > 0.5 || p.y > 0. && p.x.abs() < 7. {
            continue;
        }
        let v = high(p);
        if lived {
            hut(s, p, v, 2.2);
        } else if i % 3 == 0 {
            s.post(MUD, p, &[(2.2, v - 0.3), (2.1, v + 0.8 + odd(i + 70))], 10);
        }
    }
    wood(s, [210., 176.], 70, 9., high, |p| oval(p) < 1.3);
    if lived {
        folk(
            s,
            &[(0., 62.), (2., 60.), (-20., 40.), (24., 38.)],
            high(Vec2::new(0., 60.)),
        );
        for (i, x) in [-16., -10., 15.].into_iter().enumerate() {
            let p = Vec2::new(x, 33.);
            cow(s, p, i as f32, high(p), i);
        }
    } else {
        for i in 0..9 {
            // Baboons. They've moved in. They've each got a house and they don't go in it.
            let p = Vec2::new(-18. + 4.6 * i as f32, 30. + 9. * odd(i));
            s.boulder([116, 104, 76], p, high(p) - 0.1, 0.5);
            s.boulder([96, 84, 64], p + Vec2::new(0.4, 0.), high(p) + 0.5, 0.26);
        }
    }
}
