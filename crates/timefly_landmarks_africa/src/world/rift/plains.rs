//! Where it's flat, and you can see who's coming.
use super::*;

/// Noomotio: a small hill by a swamp, and everybody's in the swamp. `+x` is east, `+z` south.
pub(super) fn noomotio(s: &mut Site) {
    let phase = s.phase.unwrap_or("names");
    let swamp = |p: Vec2| {
        ((p - Vec2::new(-10., 62.)) / Vec2::new(150., 40.)).length() + 0.12 * slow(p, 0.06)
    };
    let high = |p: Vec2| {
        let q = ((p - Vec2::new(18., -32.)) / Vec2::new(62., 46.)).length();
        LOW + 31. * ease(1., 0.16, q + 0.08 * slow(p, 0.07))
    };
    ground(s, [190., 130.], [96, 66], high, |p, y, steep| {
        if swamp(p) < 0.72 {
            return mix([92, 128, 62], WET, 2. * slow(p, 0.11));
        }
        let c = mix([196, 184, 158], [168, 150, 104], 0.5 + 0.6 * slow(p, 0.04));
        mix(
            mix(c, [126, 138, 76], 3. - 3. * swamp(p)),
            [124, 92, 74],
            if y > 2. { 0.5 + steep } else { 0. },
        )
    });
    let herd = match phase {
        "quiet" => 16,
        "dust" => 9,
        _ => 22,
    };
    for i in 0..herd {
        let t = i as f32 / herd as f32;
        let p = Vec2::new(-112. + 210. * t, 52. + 22. * odd(i + 3));
        elephant(
            s,
            p,
            0.5 * odd(i) - 0.2,
            LOW - 0.3,
            0.45 + 0.55 * odd(i + 22),
        );
        // Everybody's elephant has got its own white bird.
        if s.near() {
            bird(s, [240, 238, 230], p + Vec2::new(0.6, 2.6), 0., LOW, 0.3);
        }
    }
    thorns(s, [180., 120.], 26, &high, &|p| {
        high(p) < 1. && swamp(p) > 0.95
    });
    let top = high(Vec2::new(18., -32.));
    match phase {
        "dust" => {
            for i in 0..12 {
                cow(
                    s,
                    Vec2::new(-84. + 5. * i as f32, 4. + 9. * odd(i + 9)),
                    0.2,
                    LOW,
                    i,
                );
            }
            folk(s, &[(-90., 6.), (-60., 2.), (-22., 8.), (-20., 9.)], LOW);
        }
        "names" => {
            // You can go up this one. It's nearly the only place you're let out.
            for (x, z) in [(14., -35.), (22., -35.), (14., -29.), (22., -29.)] {
                s.rod(
                    OAK,
                    Vec3::new(x, top - 1.5, z),
                    Vec3::new(x, top + 2.6, z),
                    0.16,
                );
            }
            s.ridged(THATCH, [18., -32., 11., 9.], top + 2.5, 2.2);
            s.block(DUST, [18., -32., 9., 7.], top - 3., top + 0.12);
            folk(
                s,
                &[(15., -30.), (17., -31.), (20., -30.), (21., -33.)],
                top + 0.12,
            );
            for k in 0..22 {
                let p = Vec2::new(-10. + 0.9 * k as f32, 8. - 1.5 * k as f32);
                s.block(
                    [172, 152, 122],
                    [p.x, p.y, 2., 1.1],
                    high(p) - 1.5,
                    high(p) + 0.3,
                );
            }
        }
        _ => {}
    }
}

/// Fischer's Tower. She looked round. `+x` is east.
pub(super) fn tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("film");
    let track = |p: Vec2| (p.y - 34. - 7. * (0.03 * p.x).sin()).abs() < 2.4;
    let high = |p: Vec2| LOW + 3.4 * ease(26., 7., p.length()) + 0.4 * slow(p, 0.08);
    ground(s, [92., 78.], [56, 48], high, |p, y, _| {
        if phase != "girl" && phase != "quiet" && track(p) {
            return [206, 184, 146];
        }
        mix(
            mix(DUST, [162, 154, 92], 0.5 + 0.7 * slow(p, 0.07)),
            [142, 106, 84],
            (y - 1.) / 3.,
        )
    });
    let tones: [Colour; 5] = [
        [126, 96, 78],
        [146, 108, 84],
        [132, 100, 82],
        [158, 120, 94],
        [172, 140, 112],
    ];
    let rings = [
        (8.6, 1.),
        (7.2, 8.),
        (6.4, 14.),
        (5., 19.),
        (3.6, 23.5),
        (1.3, 26.),
    ]
    .iter()
    .enumerate()
    .map(|(i, &(r, y))| (ring([r, 0.82 * r], 9 * i), y))
    .collect::<Vec<_>>();
    s.crag(&tones, &rings, 2.6, 0.06);
    for i in 0..s.steps(16, 11, 6) {
        let p = Vec2::from_angle(TAU * odd(i + 2)) * (9.5 + 9. * odd(i + 32));
        s.boulder(tones[i % 5], p, high(p), 0.5 + 1.5 * odd(i + 62));
    }
    thorns(s, [84., 70.], 18, &high, &|p| p.length() > 30. && !track(p));
    for i in 0..5 {
        let p = Vec2::new(-50. + 9. * i as f32, -36. - 8. * odd(i + 4));
        beast(
            s,
            Beast {
                coat: [226, 224, 216],
                size: [1.9, 1.3, 0.56],
                horns: 0.,
            },
            p,
            0.4,
            high(p),
        );
    }
    match phase {
        // They'd said goodbye, and they'd said don't look back, and it isn't fair, because what would you do.
        "girl" => folk(
            s,
            &[(18., 22.), (21., 24.), (24., 23.), (-30., 30.)],
            LOW + 0.4,
        ),
        "fischer" => {
            tent(
                s,
                [226, 218, 196],
                Vec2::new(28., 14.),
                high(Vec2::new(28., 14.)),
            );
            tent(
                s,
                [226, 218, 196],
                Vec2::new(33., 17.),
                high(Vec2::new(33., 17.)),
            );
            folk(
                s,
                &[(23., 18.), (25., 20.), (30., 21.), (35., 22.)],
                LOW + 0.3,
            );
        }
        "film" => {
            for (x, z) in [(-22., 31.), (-16., 32.), (30., 38.)] {
                bicycle(s, Vec2::new(x, z), high(Vec2::new(x, z)));
            }
            s.rod(
                [226, 92, 52],
                Vec3::new(2.5, 26., 0.),
                Vec3::new(8.8, 2.5, 7.),
                0.06,
            );
            s.figure([62, 112, 172], Vec2::new(6.6, 5.1), 11.4, 1.7);
            folk(s, &[(9., 9.), (11., 8.)], high(Vec2::new(10., 9.)));
        }
        _ => {}
    }
}

/// Two wheels and somebody. You're allowed to come here on a bicycle, and nobody's told the buffalo.
fn bicycle(s: &mut Site, p: Vec2, lo: f32) {
    if !s.near() {
        return;
    }
    for x in [-0.55, 0.55] {
        s.beam(
            [44, 44, 46],
            Vec3::new(p.x + x, lo + 0.34, p.y - 0.03),
            Vec3::new(p.x + x, lo + 0.34, p.y + 0.03),
            0.34,
        );
    }
    s.rod(
        [196, 62, 54],
        Vec3::new(p.x - 0.55, lo + 0.4, p.y),
        Vec3::new(p.x + 0.5, lo + 0.9, p.y),
        0.04,
    );
    s.figure([228, 220, 204], p, lo + 0.5, 1.4);
}

/// The Mara river, when a million and a half of them want to be on the other side of it. They go along `+x`.
pub(super) fn crossing(s: &mut Site) {
    let phase = s.phase.unwrap_or("balloon");
    let mid = |z: f32| 12. * (0.021 * z).sin();
    let off = |p: Vec2| (p.x - mid(p.y)).abs();
    let high = |p: Vec2| {
        // The bank's been trodden down where they always go, and it's a cliff where they don't.
        let gate = ease(44., 16., p.y.abs());
        let foot = 15. + 17. * gate;
        LOW + 5.2 * ease(14., foot + 2., off(p)) + 0.5 * slow(p, 0.05)
    };
    let river = |p: Vec2| off(p) < 14.5;
    ground(s, [170., 130.], [120, 92], high, |p, _, steep| {
        if river(p) {
            return mix([148, 124, 92], [128, 112, 88], 0.5 + slow(p, 0.2));
        }
        let trod = ease(46., 20., p.y.abs()) * ease(110., 40., off(p));
        mix(
            mix([172, 166, 92], [142, 152, 82], 0.5 + 0.7 * slow(p, 0.05)),
            [168, 132, 96],
            trod.max(1.6 * steep),
        )
    });
    for i in 0..s.steps(230, 110, 0) {
        let x = -128. + 250. * odd(i);
        let z = (20. + 0.12 * x.abs()) * (2. * odd(i + 300) - 1.);
        let p = Vec2::new(x, z);
        if river(p) {
            // Only the top half. The bottom half's busy.
            beast(s, WILDEBEEST, p, 0.5 * odd(i + 9) - 0.25, LOW - 0.75);
        } else {
            beast(s, WILDEBEEST, p, 0.4 * odd(i + 600) - 0.2, high(p));
        }
    }
    for (i, z) in [-52., -36., 34., 47., 62.].into_iter().enumerate() {
        croc(
            s,
            Vec2::new(mid(z) + 7. * (odd(i + 3) - 0.5), z),
            1.2 + i as f32,
            LOW,
        );
    }
    for (i, z) in [74., 80., 84., -78.].into_iter().enumerate() {
        hippo(s, Vec2::new(mid(z) - 4. + 2. * i as f32, z), i as f32, LOW);
    }
    thorns(s, [160., 120.], 22, &high, &|p| {
        p.y.abs() > 54. && off(p) > 26.
    });
    for (x, z) in [(64., -50.), (68., -52.), (71., -49.)] {
        let p = Vec2::new(x, z);
        beast(s, LION, p, 2.4, high(p));
    }
    if phase == "balloon" {
        for (i, (x, y, z)) in [(-74., 46., -62.), (58., 62., 40.)].into_iter().enumerate() {
            balloon(s, Vec3::new(x, y, z), [[206, 72, 52], [236, 184, 62]][i]);
        }
    }
}

/// A balloon, with a basket, and people in the basket being quiet for once.
fn balloon(s: &mut Site, p: Vec3, c: Colour) {
    let at = Vec2::new(p.x, p.z);
    let r = 8.5;
    let n = s.steps(14, 10, 7);
    s.post(
        c,
        at,
        &[
            (1.5, p.y + 4.),
            (0.7 * r, p.y + 9.),
            (r, p.y + 15.),
            (0.86 * r, p.y + 20.),
            (0.45 * r, p.y + 23.5),
            (0., p.y + 24.5),
        ],
        n,
    );
    s.block(OAK, [p.x, p.z, 2.6, 1.8], p.y, p.y + 1.2);
    for (x, z) in [(-1., -0.7), (1., -0.7), (1., 0.7), (-1., 0.7)] {
        s.rod(
            OAK,
            p + Vec3::new(x, 1., z),
            p + Vec3::new(1.2 * x, 4.4, 1.2 * z),
            0.05,
        );
    }
    folk(s, &[(p.x - 0.6, p.z), (p.x + 0.6, p.z)], p.y + 0.5);
}

/// Elsa's grave, by the river. `+z` is the river.
pub(super) fn elsa(s: &mut Site) {
    let phase = s.phase.unwrap_or("grave");
    let bank = |x: f32| 27. + 5. * (0.05 * x).sin();
    let high = |p: Vec2| LOW + 1.6 * ease(bank(p.x), bank(p.x) - 7., p.y) + 0.3 * slow(p, 0.09);
    ground(s, [84., 66.], [60, 48], high, |p, _, steep| {
        if p.y > bank(p.x) - 1. && p.y < bank(p.x) + 11. {
            return [122, 132, 104];
        }
        mix(
            mix([176, 132, 92], [146, 142, 84], 0.5 + 0.7 * slow(p, 0.08)),
            [142, 102, 74],
            2. * steep,
        )
    });
    let free = |p: Vec2| p.length() > 11. && (p.y < bank(p.x) - 4. || p.y > bank(p.x) + 14.);
    thorns(s, [76., 58.], 34, &high, &|p| free(p) && p.y < bank(p.x));
    for i in 0..s.steps(14, 10, 5) {
        // Palms, because they can hear the river.
        let x = -66. + 10. * i as f32;
        let p = Vec2::new(x, bank(x) - 5. + 3. * odd(i));
        let h = 9. + 4. * odd(i + 20);
        s.post([142, 122, 96], p, &[(0.3, LOW - 0.3), (0.2, LOW + h)], 5);
        for k in 0..s.steps(7, 5, 4) {
            let v = Vec2::from_angle(TAU * k as f32 / 7. + odd(i));
            let q = p + 2.9 * v;
            s.beam(
                [98, 128, 66],
                Vec3::new(p.x, LOW + h, p.y),
                Vec3::new(q.x, LOW + h - 1., q.y),
                0.22,
            );
        }
    }
    let y = high(Vec2::ZERO);
    match phase {
        "cub" => {
            tent(s, [172, 162, 122], Vec2::new(-9., -4.), y);
            tent(s, [172, 162, 122], Vec2::new(-10., 3.), y);
            s.block(OAK, [-3., -2., 1.8, 0.9], y + 0.6, y + 0.72);
            folk(s, &[(-2., -0.6), (1.4, 1.)], y);
            beast(s, LION, Vec2::new(3.6, 1.6), 2.6, y);
            beast(
                s,
                Beast {
                    size: [0.6, 0.45, 0.24],
                    ..LION
                },
                Vec2::new(5.8, 3.),
                2.2,
                y,
            );
            beast(
                s,
                Beast {
                    size: [0.6, 0.45, 0.24],
                    ..LION
                },
                Vec2::new(6.6, 2.1),
                1.1,
                y,
            );
        }
        "grave" => {
            for i in 0..22 {
                let v = Vec2::from_angle(TAU * i as f32 / 22.) * Vec2::new(2., 1.3);
                s.boulder([152, 142, 128], v, y + 0.1, 0.42 + 0.14 * odd(i));
            }
            s.block([172, 162, 146], [0., 0., 3.2, 1.9], y - 0.4, y + 0.5);
            s.block([206, 200, 186], [-0.9, 0., 0.3, 1.3], y, y + 1.3);
            folk(s, &[(4., 2.), (4.8, 1.)], y);
            // Somebody comes past. It might be a great-great-grandson. He doesn't read.
            beast(
                s,
                LION,
                Vec2::new(-20., -13.),
                0.6,
                high(Vec2::new(-20., -13.)),
            );
        }
        _ => {
            for (i, (x, z)) in [(-4., -3.), (2., 2.), (6., -4.), (11., 3.)]
                .into_iter()
                .enumerate()
            {
                beast(
                    s,
                    KOB,
                    Vec2::new(x, z),
                    0.9 * i as f32,
                    high(Vec2::new(x, z)),
                );
            }
            elephant(
                s,
                Vec2::new(-22., 12.),
                0.4,
                high(Vec2::new(-22., 12.)),
                0.9,
            );
        }
    }
}
