//! The bits with nobody in. There's always somebody, though. Sometimes it's a fish.
use super::*;

/// A gazelle.
const GAZELLE: Beast = Beast {
    coat: [206, 166, 116],
    size: [1., 0.7, 0.32],
    horns: 0.35,
};

/// The Khaybar kite. It's walls, and they're all going the same way, and if you're a gazelle that's very bad news. You
/// can only see what it is from up here. I think they drew it for flies.
pub(super) fn kite(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [420., 340.];
    let high = move |p: Vec2| {
        let side = ease(414., 350., p.x.abs()) * ease(334., 280., p.y.abs());
        LOW + side * (3. + 1.1 * slow(p, 0.018))
    };
    ground(s, half, [110, 90], high, |p, _, _| {
        let lava = mix([72, 64, 64], [96, 84, 80], 0.5 + 0.8 * slow(p, 0.02));
        let pale = mix([176, 146, 116], lava, ease(0.62, 0.5, slow(p, 0.013)));
        if now {
            pale
        } else {
            mix(pale, [122, 132, 82], 0.35)
        }
    });
    let c: Colour = [172, 152, 130];
    let mut wall = |a: (f32, f32), b: (f32, f32), h: f32| {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = ((b - a).length() / 24.).ceil() as usize;
        for i in 0..n {
            let (p, q) = (
                a.lerp(b, i as f32 / n as f32),
                a.lerp(b, (i + 1) as f32 / n as f32),
            );
            if now && (i * 7 + n) % 13 == 5 {
                continue;
            }
            let (u, v) = (point(p, high(p) + h), point(q, high(q) + h));
            s.girder(c, 1.7, u, v, [u.y - 1.4, v.y - 1.4]);
        }
    };
    let h = if now { 0.7 } else { 1.1 };
    // The head, with points on, like a star that's been sat on.
    let head = [
        (150., -14.),
        (176., -62.),
        (206., -46.),
        (258., -70.),
        (250., -26.),
        (292., 4.),
        (248., 24.),
        (250., 70.),
        (206., 46.),
        (172., 60.),
        (150., 14.),
    ];
    for w in head.windows(2) {
        wall(w[0], w[1], h);
    }
    // And the arms.
    wall((150., -14.), (20., -40.), h);
    wall((20., -40.), (-190., -128.), h);
    wall((150., 14.), (10., 46.), h);
    wall((10., 46.), (-230., 110.), h);
    // A mustatil. It's a rectangle. It's the oldest rectangle I've seen.
    for (a, b) in [
        ((-60., -226.), (110., -196.)),
        ((-65., -198.), (105., -168.)),
        ((-60., -226.), (-65., -198.)),
        ((110., -196.), (105., -168.)),
    ] {
        wall(a, b, h + 0.3);
    }
    for (i, (x, z)) in [
        (176., -62.),
        (258., -70.),
        (292., 4.),
        (250., 70.),
        (172., 60.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z) + 3.4 * (Vec2::new(x, z) - Vec2::new(212., 0.)).normalize();
        let y = high(p);
        s.ring(tone(c, 9), p, [2., 3.4], y - 0.5, y + 1.2);
        if !now {
            folk(s, &[(p.x + 0.3 * i as f32, p.y)], y);
        }
    }
    if now {
        folk(s, &[(140., 90.), (141.6, 90.6)], high(Vec2::new(140., 90.)));
    } else {
        for i in 0..26 {
            let p = Vec2::new(20. + 170. * odd(i), -16. + 34. * odd(i + 60));
            beast(s, GAZELLE, p, 0.3 * odd(i), high(p));
        }
        let all: Vec<_> = (0..9)
            .map(|i| (-20. - 4. * odd(i), -32. + 8. * i as f32))
            .collect();
        folk(s, &all, high(Vec2::new(-20., 0.)));
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(-300. + 600. * odd(i + 30), -230. + 460. * odd(i + 170));
        if p.y.abs() > 130. && p.y > -160. {
            thorn(s, p, high(p), 3.6 + 2. * odd(i));
        }
    }
    let p = Vec2::new(-120., 170.);
    bush(s, p, high(p), 9., 1);
}

/// Farasan. It's an island made of old coral, so if you look at the floor it's got shells in. There's gazelles on it.
/// Nobody knows how they got there. They look embarrassed.
pub(super) fn farasan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 190.];
    let shore = |p: Vec2| p.y - 24. + 26. * (0.021 * p.x).sin() + 7. * slow(p, 0.05);
    let high = move |p: Vec2| {
        let side = ease(226., 184., p.x.abs()) * ease(-186., -140., p.y);
        LOW + side
            * (1.2 * ease(0., -4., shore(p))
                + 3.4 * ease(-34., -44., shore(p))
                + 0.3 * slow(p, 0.06) * ease(-8., -14., shore(p)))
    };
    ground(s, half, [132, 108], high, |p, _, _| {
        let d = shore(p);
        if d > -0.6 {
            return mix(
                [112, 206, 196],
                [42, 126, 156],
                ease(0., 90., d + 20. * slow(p, 0.03)),
            );
        }
        mix([232, 222, 196], [206, 190, 156], 0.5 + 0.8 * slow(p, 0.05))
    });
    for i in 0..s.steps(70, 44, 14) {
        // Mangroves. They stand in the sea with their trousers rolled up.
        let x = -150. + 190. * odd(i + 10);
        let z = 24. - 26. * (0.021 * x).sin() - 1. + 9. * odd(i + 90);
        let p = Vec2::new(x, z);
        let h = 2.6 + 1.6 * odd(i);
        bush(s, p, LOW - 0.1, h, i);
    }
    for i in 0..if now { 11 } else { 20 } {
        let p = Vec2::new(-60. + 13. * (i % 8) as f32, -66. - 17. * (i / 8) as f32);
        let p = p + 7. * Vec2::new(odd(i), odd(i + 40));
        beast(s, GAZELLE, p, 6. * odd(i), high(p));
    }
    for i in 0..14 {
        let x = 60. + 6. * i as f32;
        let p = Vec2::new(x, 32. - 26. * (0.021 * x).sin() + 9. * odd(i));
        let c: Colour = if i % 4 == 3 {
            [226, 206, 196]
        } else {
            [236, 156, 156]
        };
        bird(s, c, p, 6. * odd(i), LOW - 0.05, 0.8);
    }
    dhow(s, Vec2::new(26., 100.), 0.5, LOW);
    if now {
        dhow(s, Vec2::new(-70., 120.), 2.6, LOW);
    }
    for (x, z) in [(96., 84.), (108., 92.)] {
        // A dugong. It's a cow that went for a paddle.
        s.placed(Vec2::new(x, z), 0.4, |s| {
            s.boulder([126, 116, 112], Vec2::ZERO, LOW - 0.9, 1.1);
            s.boulder([126, 116, 112], Vec2::new(1.2, 0.), LOW - 0.6, 0.7);
        });
    }
    for i in 0..s.steps(26, 18, 6) {
        let p = Vec2::new(-150. + 300. * odd(i + 300), -50. - 70. * odd(i + 340));
        if shore(p) < -46. {
            thorn(s, p, high(p), 3. + 1.5 * odd(i));
        }
    }
    let p = Vec2::new(-90., -76.);
    bush(s, p, high(p), 7., 1);
}

/// Wadi al-Disah. There's big red rocks, and a river at the bottom, and it's all palms. It's like a street where
/// everybody's moved out and the plants have moved in.
pub(super) fn disah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 260.];
    let mid = |x: f32| 30. * (0.012 * x).sin();
    let edge = move |p: Vec2| {
        let bays = 15. * (0.055 * p.x).sin() + 9. * (0.13 * p.x + 1.).sin();
        (p.y - mid(p.x)).abs() - 46. - bays
    };
    let high = move |p: Vec2| {
        let side = ease(294., 226., p.x.abs()) * ease(254., 190., p.y.abs());
        let notch = 0.66 + 0.34 * ease(-0.5, 0.2, (0.06 * p.x + 0.02 * p.y).sin());
        let cliff =
            92. * notch * ease(0., 12., edge(p)) + 14. * slow(p, 0.03) * ease(10., 40., edge(p));
        LOW + side * (2. + cliff + 0.5 * slow(p, 0.05)).max(0.)
    };
    let brook = move |p: Vec2| (p.y - mid(p.x) - 7. * (0.05 * p.x).sin()).abs();
    ground(s, half, [150, 130], high, |p, y, steep| {
        if steep > 0.9 {
            let band = (0.24 * y + slow(p, 0.03)).sin();
            return mix([196, 112, 82], [152, 84, 66], 0.5 + 0.5 * band);
        }
        if edge(p) > 4. {
            return mix([206, 142, 106], [172, 112, 86], 0.5 + 0.8 * slow(p, 0.04));
        }
        if brook(p) < 3.4 {
            return [112, 156, 146];
        }
        mix(
            [112, 146, 72],
            [196, 162, 116],
            ease(14., 34., brook(p) + 8. * slow(p, 0.06)),
        )
    });
    for (i, (x, z, r, h)) in [
        (-60., 12., 13., 78.),
        (54., -14., 11., 66.),
        (128., 30., 14., 84.),
    ]
    .into_iter()
    .enumerate()
    {
        // One that's standing by itself, to see what it's like.
        let p = Vec2::new(x, z + if i == 1 { -6. } else { 14. });
        let y = LOW + 2.;
        let rock = |k: i32| tone([186, 106, 78], k);
        let rows = [
            (1.16 * r, y - 1.),
            (r, y + 0.3 * h),
            (1.06 * r, y + 0.5 * h),
            (0.86 * r, y + 0.8 * h),
            (0.5 * r, y + h),
        ];
        s.post(rock(4 * i as i32), p, &rows, 9);
    }
    for i in 0..s.steps(150, 96, 34) {
        let x = -210. + 420. * odd(i + 70);
        let p = Vec2::new(x, mid(x) - 30. + 60. * odd(i + 570));
        if brook(p) > 4. && edge(p) < -12. {
            palm(s, p, high(p), 6. + 3. * odd(i));
        }
    }
    let ibex = Beast {
        coat: [172, 132, 96],
        size: [1.2, 0.9, 0.42],
        horns: 0.9,
    };
    for i in 0..if now { 4 } else { 9 } {
        let x = 6. + 6. * i as f32;
        let p = Vec2::new(x, mid(x) + 26. + 5. * odd(i));
        beast(s, ibex, p, 6. * odd(i), high(p));
    }
    if now {
        folk(
            s,
            &[(-20., -10.), (-18.6, -10.6), (-22., -9.)],
            high(Vec2::new(-20., -10.)),
        );
    } else {
        for i in 0..3 {
            let x = -34. + 8. * i as f32;
            let p = Vec2::new(x, mid(x) + 24.);
            tent(s, [72, 64, 62], p, high(p));
        }
        folk(s, &[(-24., 10.), (-22., 10.6)], high(Vec2::new(-24., 10.)));
    }
}

/// The reef at Haql. The beach has got nothing on it at all. Then you put your head under, and that's where everybody is.
pub(super) fn reef(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 180.];
    let shore = |p: Vec2| p.y + 36. + 13. * (0.03 * p.x).sin() + 5. * slow(p, 0.06);
    let high = move |p: Vec2| {
        let side = ease(206., 160., p.x.abs()) * ease(-176., -130., p.y);
        let hills = 26. * ease(-24., -96., shore(p)) * (0.7 + 0.5 * slow(p, 0.03));
        LOW + side * (2. * ease(0., -12., shore(p)) + hills).max(0.)
    };
    ground(s, half, [124, 106], high, |p, _, _| {
        let d = shore(p);
        if d < 0.6 {
            let rock = mix([186, 142, 112], [146, 106, 86], 0.5 + 0.8 * slow(p, 0.04));
            return mix([232, 212, 172], rock, ease(-14., -34., d));
        }
        let lip = d - 46. - 10. * slow(p, 0.05);
        if lip > 6. {
            return mix([32, 92, 136], [18, 56, 102], ease(0., 50., lip));
        }
        let shallow = mix([126, 212, 202], [72, 166, 172], ease(0., 40., d));
        mix(
            shallow,
            [142, 126, 92],
            ease(-0.1, 0.5, slow(p, 0.19)) * ease(8., 18., d),
        )
    });
    if s.full() {
        // Coral. It looks like a garden and it's all animals.
        let tints: [Colour; 5] = [
            [226, 126, 106],
            [236, 186, 92],
            [172, 112, 166],
            [232, 152, 162],
            [146, 176, 102],
        ];
        for i in 0..110 {
            let x = -130. + 260. * odd(i + 20);
            let z = -36. - 13. * (0.03 * x).sin() + 14. + 34. * odd(i + 420);
            s.boulder(tints[i % 5], Vec2::new(x, z), LOW - 0.5, 0.5 + 0.5 * odd(i));
        }
    }
    if s.near() {
        // A whale shark. It's got spots, and it's only after soup.
        s.placed(Vec2::new(26., 52.), 0.5, |s| {
            let c: Colour = [72, 92, 112];
            for (x, r) in [(-3., 0.7), (-1.4, 1.), (0.4, 1.15), (2.2, 1.1), (3.4, 0.8)] {
                s.boulder(c, Vec2::new(x, 0.), LOW - 0.75 * r, r);
            }
            s.taper(c, [0., 0., 1.4, 0.2], LOW, LOW + 1.1, [0.3, 0.1]);
            s.taper(c, [-5., 0., 1.2, 0.2], LOW - 0.3, LOW + 1.4, [0.3, 0.1]);
        });
        for i in 0..6 {
            // Dolphins. They go round and round in the air. I asked why and they did it again.
            let p = Vec2::new(-60. + 7. * i as f32, 66. + 5. * odd(i));
            let y = LOW + 0.5 + 1.6 * odd(i + 3);
            let c: Colour = [112, 122, 136];
            s.beam(
                c,
                Vec3::new(p.x - 0.9, y - 0.3, p.y),
                Vec3::new(p.x, y + 0.2, p.y),
                0.46,
            );
            s.beam(
                c,
                Vec3::new(p.x, y + 0.2, p.y),
                Vec3::new(p.x + 1., y - 0.1, p.y),
                0.36,
            );
        }
    }
    if now {
        let p = Vec2::new(44., 20.);
        s.placed(p, 0.3, |s| {
            s.taper(WHITE, [0., 0., 8., 2.6], LOW - 0.4, LOW + 1.1, [9., 3.]);
            s.block([72, 132, 166], [-0.6, 0., 3., 2.2], LOW + 2.9, LOW + 3.05);
            for x in [-1.9, 0.7] {
                s.block(WHITE, [x, 0.9, 0.1, 0.1], LOW + 1., LOW + 2.9);
            }
            folk(s, &[(2.4, 0.), (-2.6, 0.)], LOW + 1.1);
        });
        folk(s, &[(0., -50.), (1.4, -50.4), (30., -56.)], LOW + 1.9);
    } else {
        dhow(s, Vec2::new(54., 34.), 0.4, LOW);
        for i in 0..4 {
            let p = Vec2::new(-20. + 8. * i as f32, -58. - 3. * odd(i));
            camel(s, p, 6. * odd(i), high(p));
        }
    }
    for i in 0..s.steps(12, 9, 4) {
        let p = Vec2::new(-90. + 16. * i as f32, -62. - 9. * odd(i));
        thorn(s, p, high(p), 3. + 1.4 * odd(i));
    }
    let p = Vec2::new(-48., -98.);
    bush(s, p, high(p), 18., 1);
}
