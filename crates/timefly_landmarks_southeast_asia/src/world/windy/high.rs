//! Four steep places: a crack, a landslide, a wood and a hill to look up from.
use super::*;

/// The Aksu canyon, in the western Tien-Shan. It's half a kilometre down, and the tulips go right to the edge.
pub(super) fn aksu(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [250., 230.];
    let mid = |x: f32| 17. * (0.024 * x).sin() + 6. * (0.06 * x + 1.).sin();
    let deep = |p: Vec2| (p.y - mid(p.x)).abs();
    let high = |p: Vec2| {
        let d = deep(p) + 3.4 * wobble(p, 0.16, 0.13);
        // In steps, like something that was going to stop and then didn't.
        let steps = 0.34 * ease(7., 22., d) + 0.3 * ease(27., 38., d) + 0.36 * ease(46., 58., d);
        2. + 118. * steps
            + 16. * ease(70., 190., d) * f32::from(p.y < 0.)
            + 1.4 * wobble(p, 0.07, 0.08)
    };
    let water = |p: Vec2| deep(p) < 5.;
    ground(s, half, [180, 166], high, |p, y, steep| {
        if water(p) {
            return mix(
                [142, 192, 196],
                [232, 240, 240],
                0.3 + 0.7 * wobble(p, 0.5, 0.4),
            );
        }
        let rock = mix(
            [186, 156, 128],
            [152, 126, 108],
            0.5 + 0.5 * (0.42 * y).sin(),
        );
        let grass = mix(
            [122, 156, 72],
            [156, 166, 88],
            0.5 + 0.6 * wobble(p, 0.09, 0.07),
        );
        mix(grass, rock, 2.2 * steep - 0.9)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    for i in 0..s.steps(150, 110, 60) {
        let p = Vec2::new(-190. + 380. * odd(i + 5), -160. + 320. * odd(i + 505));
        let (d, u) = (deep(p), (p / Vec2::from(half)).length());
        if (22. ..28.).contains(&d) || (38. ..47.).contains(&d) || (d > 88. && u < 0.78) {
            // Juniper, mostly lying down.
            s.boulder(
                tone([72, 98, 66], (i % 4) as i32 * 6 - 8),
                p,
                lo(p) + 0.8,
                1.6 + 1.4 * odd(i + 905),
            );
        }
    }
    let lawn = Vec2::new(0., 90.);
    if s.near() {
        for i in 0..420 {
            let u = Vec2::new(2. * odd(i + 15) - 1., 2. * odd(i + 1015) - 1.);
            let p = lawn + u * Vec2::new(62., 24.);
            let c = [[216, 46, 42], [232, 92, 42], [238, 190, 62]][i % 3];
            let y = lo(p);
            s.post(c, p, &[(0.05, y), (0.22, y + 0.4), (0.13, y + 0.66)], 5);
        }
    }
    for i in 0..5 {
        // Marmots. One of them's on duty, and the rest are just shouting.
        let p = Vec2::new(-26. + 8. * i as f32, 82. + 4. * (i % 2) as f32);
        if s.near() {
            s.taper(
                [166, 118, 72],
                [p.x, p.y, 0.34, 0.34],
                lo(p) - 0.1,
                lo(p) + 0.6,
                [0.22, 0.22],
            );
            s.boulder([136, 92, 58], p, lo(p) + 0.68, 0.16);
        }
    }
    let p = Vec2::new(36., 74.);
    leopard(s, [206, 204, 198], p, -0.4, lo(p));
    match phase {
        "rangers" => {
            for i in 0..3 {
                let p = Vec2::new(-8. + 7. * i as f32, 106.);
                beast(
                    s,
                    [[122, 78, 52], [82, 62, 52], [176, 142, 106]][i],
                    p,
                    0.2,
                    lo(p),
                    [1.6, 0.6, 0.7],
                    0.8,
                );
                folk(s, &[(p.x, p.y)], lo(p) + 0.9);
            }
        }
        "park" => {
            folk(
                s,
                &[(-6., 78.), (0., 77.), (5., 78.), (10., 80.)],
                lo(Vec2::new(2., 78.)),
            );
        }
        _ => {}
    }
}

/// Any cat with a long tail for wrapping up in.
fn leopard(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32) {
    beast(s, c, p, turn, lo, [1.4, 0.5, 0.46], 0.42);
    if s.near() {
        s.placed(p, turn, |s| {
            s.boulder(c, Vec2::new(0.94, 0.), lo + 0.86, 0.23);
            for i in 0..8 {
                let v = Vec2::new(
                    -0.5 + 0.28 * (i / 2) as f32,
                    0.2 * (2 * (i % 2)) as f32 - 0.2,
                );
                s.boulder(tone(c, -110), v, lo + 0.8 + 0.04 * (i % 3) as f32, 0.075);
            }
            s.beam(
                tone(c, -14),
                Vec3::new(-0.66, lo + 0.8, 0.),
                Vec3::new(-1.6, lo + 0.34, 0.2),
                0.09,
            );
        });
    }
}

/// The Usoi dam, in the Pamirs. Nobody built it. A mountain fell over in the night.
pub(super) fn usoi(s: &mut Site) {
    let phase = s.phase.unwrap_or("watched");
    let half = [320., 290.];
    let fell = phase != "quiet" && phase != "village";
    let level = match phase {
        "fallen" => 30.,
        "watched" => 58.,
        _ => 0.,
    };
    let mid = |x: f32| 24. * (0.015 * x).sin();
    let base = |p: Vec2| {
        let d = (p.y - mid(p.x)).abs();
        let teeth = 1. + 0.16 * (0.045 * p.x).sin() + 0.1 * (0.11 * p.x + 2.).sin();
        2. + 5. * ease(4., 22., d)
            + 128. * teeth * ease(26., 170., d)
            + 5. * wobble(p, 0.07, 0.06) * ease(26., 60., d)
    };
    // Where it fell from, and where it's got to.
    let scar = |p: Vec2| {
        let q = (p - Vec2::new(-20., -128.)) / Vec2::new(66., 74.);
        ease(1., 0.55, q.length())
    };
    let heap = |p: Vec2| {
        let t = (p.x + 20.) / 78.;
        74. * ease(1., 0.3, t.abs())
            * ease(120., 40., (p.y - mid(p.x)).abs())
            * (1. + 0.07 * wobble(p, 0.13, 0.12))
    };
    let high = |p: Vec2| {
        let b = base(p);
        if fell {
            (b * (1. - 0.36 * scar(p))).max(heap(p) + 2.)
        } else {
            b
        }
    };
    let drowned = |p: Vec2| fell && p.x > -20. && high(p) < level;
    let top = |p: Vec2| if drowned(p) { level } else { high(p) };
    let river = |p: Vec2| (p.y - mid(p.x)).abs() < 5. && (!fell || p.x < -96.);
    ground(s, half, [170, 154], top, |p, y, steep| {
        if drowned(p) {
            return mix([66, 148, 168], [36, 92, 132], (level - high(p)) / 40.);
        }
        if river(p) {
            return [122, 172, 176];
        }
        if fell && heap(p) + 2. >= high(p) - 0.01 && heap(p) > 1. {
            return mix(
                [176, 160, 142],
                [132, 122, 114],
                0.5 + 0.7 * wobble(p, 0.19, 0.21),
            );
        }
        if fell && scar(p) > 0.1 {
            return [206, 186, 162];
        }
        let c = mix([146, 128, 108], [122, 108, 98], 0.9 * steep);
        let c = mix([132, 142, 82], c, 0.12 * (y - 7.));
        mix(c, [240, 243, 246], 0.06 * (y - 104.))
    });
    let lo = |p: Vec2| top(p) + LOW - 0.4;
    // Big square stones, up out of the way. They're from last time. There's always a last time.
    for (i, (x, z)) in [(-210., -120.), (120., 118.), (210., -104.), (-150., 126.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        s.block(
            tone([150, 138, 124], i as i32 * 5 - 8),
            [x, z, 7., 5.],
            lo(p) - 4.,
            lo(p) + 3.,
        );
    }
    if fell {
        for i in 0..s.steps(120, 80, 40) {
            let p = Vec2::new(-80. + 120. * odd(i + 9), -80. + 160. * odd(i + 709));
            if heap(p) > 30. && !drowned(p) {
                s.boulder(
                    tone([162, 148, 134], (i % 5) as i32 * 6 - 12),
                    p,
                    lo(p),
                    1.8 + 3. * odd(i + 1409),
                );
            }
        }
        // It leaks, all along the bottom, and that's what's keeping it from coming over the top.
        for i in 0..7 {
            let p = Vec2::new(-100., -15. + 5. * i as f32 + mid(-100.));
            let q = p - Vec2::X * 9.;
            s.rod([226, 238, 240], point(p, lo(p) + 0.4), point(q, lo(q)), 0.6);
        }
    }
    if phase == "village" {
        for i in 0..12 {
            let p = Vec2::new(
                -60. + 17. * (i % 6) as f32,
                mid(-10.) + 23. + 11. * (i / 6) as f32,
            );
            let y = lo(p);
            let c = tone([186, 160, 126], i % 3 * 8 - 8);
            s.block(c, [p.x, p.y, 8., 6.4], y - 3., y + 2.8);
            s.block([152, 132, 104], [p.x, p.y, 8.8, 7.2], y + 2.7, y + 3.);
            s.block(SOOT, [p.x, p.y - 3.2, 1., 0.12], y, y + 1.9);
        }
        for i in 0..14 {
            let p = Vec2::new(-66. + 9. * i as f32, 14. + mid(-66. + 9. * i as f32));
            tree(s, [142, 166, 76], p, lo(p), 7. + 3. * odd(i + 77));
        }
        let q = lo(Vec2::new(0., 17.));
        folk(s, &[(-24., 17.), (-6., 17.), (10., 18.), (24., 20.)], q);
    }
    if phase == "watched" {
        let p = Vec2::new(-16., 44.);
        let y = lo(p);
        cottage(
            s,
            [[206, 202, 190], [92, 122, 152]],
            [p.x, p.y, 9., 5.4],
            y + 0.6,
            2.7,
        );
        s.rod(
            SOOT,
            point(p + 7. * Vec2::X, y),
            point(p + 7. * Vec2::X, y + 7.),
            0.09,
        );
        folk(s, &[(-10., 50.), (-6., 51.)], lo(Vec2::new(-8., 50.)));
    }
}

/// Golestan, in Iran. It's what's left of a wood that used to go on for ever, and it's autumn.
pub(super) fn golestan(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    let half = [230., 210.];
    let brook = [
        (-30., -210., 2.4),
        (-14., -70., 3.),
        (12., 10., 3.4),
        (-6., 90., 4.),
        (20., 210., 4.4),
    ];
    let high = |p: Vec2| {
        let d = along(p, &brook);
        2. + 2. * ease(0., 5., d)
            + 76. * ease(18., 150., d) * ease(190., -120., p.y)
            + 2.4 * wobble(p, 0.06, 0.07) * ease(8., 30., d)
    };
    ground(s, half, [134, 122], high, |p, _, steep| {
        if along(p, &brook) < 0. {
            return mix(
                [112, 152, 146],
                [222, 232, 226],
                0.3 + 0.6 * wobble(p, 0.4, 0.5),
            );
        }
        let c = mix(
            [176, 122, 66],
            [142, 132, 72],
            0.5 + 0.6 * wobble(p, 0.12, 0.1),
        );
        mix(c, [132, 122, 112], 1.2 * steep - 0.9)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let glade = |p: Vec2| ((p - Vec2::new(26., 40.)) / Vec2::new(30., 24.)).length();
    // The biggest one's always been at the top.
    for x in [-150., 140.] {
        let p = Vec2::new(x, -76.);
        tree(s, [216, 142, 56], p, lo(p), 27.);
    }
    for i in 0..s.steps(660, 520, 400) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1311) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.83 || along(p, &brook) < 5. || glade(p) < 1.1 {
            continue;
        }
        const LEAVES: [Colour; 6] = [
            [206, 92, 42],
            [226, 152, 52],
            [122, 142, 62],
            [186, 62, 46],
            [216, 182, 72],
            [92, 122, 62],
        ];
        let c = tone(
            LEAVES[(6. * odd(i + 2311)) as usize % 6],
            (i % 3) as i32 * 7 - 7,
        );
        tree(s, c, p, lo(p), 12. + 7. * odd(i + 3311));
    }
    for i in 0..4 {
        let p = Vec2::new(16. + 8. * i as f32, 34. + 6. * (i % 2) as f32);
        deer(s, p, 1.3 * i as f32, lo(p), i % 2 == 1);
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "quiet" => tiger(s, Vec2::new(26., 54.), -2., y(26., 54.)),
        "listed" => {
            folk(s, &[(20., 52.), (24., 54.), (29., 53.)], y(24., 53.));
            leopard(s, [212, 166, 92], Vec2::new(46., 30.), 2.6, y(46., 30.));
        }
        _ => {
            leopard(s, [212, 166, 92], Vec2::new(46., 30.), 2.6, y(46., 30.));
            tent(s, [186, 176, 142], [18., 54.], y(18., 54.));
            folk(s, &[(23., 54.), (26., 55.)], y(24., 54.));
        }
    }
}

/// Sakhalvasho, above Batumi. In autumn, everything with a beak that hooks comes past here, all at once.
pub(super) fn raptors(s: &mut Site) {
    let phase = s.phase.unwrap_or("count");
    let half = [200., 180.];
    let high = |p: Vec2| {
        let r = (p / Vec2::new(74., 62.)).length();
        2. + 44. * ease(2.3, 0.2, r) + 3. * wobble(p, 0.05, 0.06) * ease(0.3, 0.9, r)
    };
    let tea = |p: Vec2| phase != "quiet" && p.y > 26. && p.x.abs() < 96. && p.y < 116.;
    ground(s, half, [132, 119], high, |p, _, _| {
        if tea(p) {
            return [122, 132, 72];
        }
        mix(
            [82, 128, 62],
            [122, 156, 76],
            0.5 + 0.6 * wobble(p, 0.09, 0.1),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let open = |p: Vec2| (p / Vec2::new(34., 24.)).length() < 1.;
    jungle(s, half, 560, [13., 0.], lo, |p| !open(p) && !tea(p));
    if phase != "quiet" {
        // Tea, in long green caterpillars.
        for j in 0..10 {
            let z = 33. + 8.4 * j as f32;
            let n = s.steps(24, 14, 8);
            for i in 0..n {
                let [a, b] = [i, i + 1].map(|k| {
                    let p = Vec2::new(-88. + 176. * k as f32 / n as f32, z);
                    point(p, lo(p) + 0.3)
                });
                s.beam([62, 112, 52], a, b, 0.9);
            }
        }
    }
    // Round and round, all the way up, and then off to Africa without flapping.
    let n = 120;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = 0.61 * i as f32;
        let r = 15. + 13. * odd(i + 7) + 10. * t;
        let at = Vec3::new(
            -18. + r * a.cos() + 26. * t,
            66. + 84. * t,
            -34. + r * a.sin(),
        );
        let c = [[92, 72, 56], [126, 98, 72], [66, 56, 52]][i % 3];
        glider(s, c, at, a + 0.5 * PI, 2.6 + 1.2 * odd(i + 207));
    }
    for i in 0..40 {
        let t = i as f32 / 40.;
        let at = Vec3::new(
            20. + 110. * t,
            148. - 26. * t,
            -30. + 14. * (odd(i + 407) - 0.5),
        );
        glider(s, [92, 72, 56], at, 0., 2.6);
    }
    let y = lo(Vec2::ZERO);
    match phase {
        "tea" => {
            let who: Vec<_> = (0..8).map(|i| (-60. + 15. * i as f32, 45.7)).collect();
            for &p in &who {
                folk(s, &[p], lo(Vec2::from(p)));
            }
            // Somebody with a hawk, that they've borrowed. It goes back up when the quails have gone.
            folk(s, &[(4., 2.)], y);
            bird(s, [112, 92, 76], Vec2::new(4.7, 2.), 0.4, y + 1.1, 0.6);
        }
        "count" => {
            s.block([196, 190, 180], [0., 0., 12., 7.], y - 1., y + 0.5);
            for x in [-5.4, 5.4] {
                for z in [-3., 3.] {
                    s.block(OAK, [x, z, 0.26, 0.26], y + 0.4, y + 3.4);
                }
            }
            s.ridged([152, 92, 66], [0., 0., 13., 8.], y + 3.3, 1.5);
            folk(
                s,
                &[(-4., -2.4), (-1.6, -2.6), (1., -2.4), (3.6, -2.6), (0., 1.)],
                y + 0.5,
            );
            if s.near() {
                for x in [-2.8, 2.3] {
                    let top = Vec3::new(x, y + 1.9, -2.9);
                    for v in [[-0.4, 0.3], [0.4, 0.3], [0., -0.4]] {
                        s.rod(SOOT, top, Vec3::new(x + v[0], y + 0.5, -2.9 + v[1]), 0.03);
                    }
                    s.rod(
                        SOOT,
                        top + Vec3::new(0., 0., 0.3),
                        top + Vec3::new(0., 0.3, -0.4),
                        0.08,
                    );
                }
            }
            folk(s, &[(12., 6.), (15., 7.), (18., 5.)], y);
        }
        _ => {}
    }
}
