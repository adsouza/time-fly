//! Three woods up in the fog: one that falls down, one that's been eaten, and one with a rumour in it.
use super::*;
use timefly_landmarks_kit::world::falls::Fall;

/// The Anmon falls, in Shirakami. There are three, one after another, and they come round corners.
pub(super) fn anmon(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [190., 210.];
    let run = [
        (0., -40., 6.),
        (10., 30., 6.),
        (-12., 110., 6.),
        (6., 210., 6.),
    ];
    let above = [(-24., -210., 4.), (8., -130., 4.4), (0., -66., 5.)];
    let step = |z: f32| {
        if z < -66. {
            74.
        } else if z < 34. {
            32.
        } else {
            0.
        }
    };
    let rim = |p: Vec2| {
        let mid = 8. * (0.03 * p.y).sin();
        ((p.x - mid).abs() - 23. - 0.05 * (p.y + 66.).max(0.)).max(-68. - p.y)
    };
    let high = |p: Vec2| {
        let floor =
            1. + if p.y < -66. { 74. } else { step(p.y) } + 1.4 * wobble(p, 0.2, 0.17).abs();
        let top = 84. + 26. * ease(-60., -190., p.y) - 40. * ease(70., 190., p.y)
            + 4. * wobble(p, 0.05, 0.04);
        let bed = top - 6. * ease(6., 0., along(p, &above));
        let t = ease(-7., 4., rim(p));
        floor * (1. - t) + bed * t
    };
    let wet = |p: Vec2| {
        if rim(p) > 0. {
            along(p, &above)
        } else {
            along(p, &run)
        }
    };
    ground(s, half, [126, 136], high, |p, _, steep| {
        if wet(p) < 0. {
            return mix(
                [122, 168, 160],
                [228, 238, 234],
                0.4 + 0.6 * wobble(p, 0.4, 0.5),
            );
        }
        let c = mix(
            [122, 142, 72],
            [152, 132, 82],
            0.5 + 0.6 * wobble(p, 0.09, 0.1),
        );
        mix(c, [132, 124, 116], 1.2 * steep - 0.8)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // Beech, with pale trunks, and every green there is.
    jungle(s, half, 700, [16., 0.], lo, |p| rim(p) > 7. && wet(p) > 4.);
    for (at, y, drop) in [
        (Vec2::new(-7.4, -67.4), 80., 47.),
        (Vec2::new(6.4, 34.4), 34.4, 33.),
    ] {
        for (x, w) in [(-2.6, 5.), (2.4, 5.6)] {
            s.waterfall(Fall {
                lip: Vec3::new(at.x + x, y, at.y),
                out: Vec2::Y,
                wide: w,
                drop,
                throw: 4.6,
            });
        }
    }
    for i in 0..s.steps(24, 18, 9) {
        let p = Vec2::new(-22. + 44. * odd(i + 3), 46. + 90. * odd(i + 203));
        if rim(p) < -6. {
            s.boulder(
                tone([142, 134, 126], (i % 5) as i32 * 4 - 8),
                p,
                lo(p) + 0.5,
                1. + 1.6 * odd(i + 403),
            );
        }
    }
    let floor = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "hunters" => {
            folk(
                s,
                &[(14., 120.), (16., 124.), (13., 128.), (17., 131.)],
                floor(15., 125.),
            );
            let p = Vec2::new(20., 142.);
            s.ridged([186, 162, 112], [p.x, p.y, 5., 4.4], lo(p) - 0.1, 3.);
            // They ask the mountain for one bear, and say sorry to it properly.
            let q = Vec2::new(60., 150.);
            beast(s, [46, 42, 42], q, 0.6, lo(q), [1.7, 0.9, 0.9], 0.5);
        }
        "saved" | "park" => {
            for i in 0..10 {
                let z = 50. + 12. * i as f32;
                let x = 14. + 8. * (0.03 * z).sin();
                s.block(
                    OAK,
                    [x, z, 1.6, 12.],
                    floor(x, z).max(4.) - 0.2,
                    floor(x, z).max(4.) + 0.1,
                );
                s.block(
                    OAK,
                    [x, z, 0.24, 0.24],
                    floor(x, z) - 2.,
                    floor(x, z).max(4.),
                );
            }
            folk(s, &[(15., 60.), (16., 72.), (20., 74.)], 5.);
        }
        _ => {}
    }
}

/// Wuyipeng, in Wolong. Bamboo, and something eating it.
pub(super) fn pandas(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let half = [160., 140.];
    let high = |p: Vec2| {
        2. + 62.
            * ease(60., -130., p.y)
            * (1. - 0.9 * ease(1.5, 0.9, (p / Vec2::new(40., 22.)).length()))
            + 26. * 0.9 * ease(1.5, 0.9, (p / Vec2::new(40., 22.)).length())
            + 1.6 * wobble(p, 0.08, 0.09)
    };
    ground(s, half, [120, 106], high, |p, y, _| {
        let c = mix(
            [88, 116, 58],
            [122, 130, 72],
            0.5 + 0.6 * wobble(p, 0.1, 0.12),
        );
        // It's snowed a bit, at the top. It was only passing.
        mix(c, [232, 236, 236], 0.09 * (y - 48.))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let yard = |p: Vec2| (p / Vec2::new(40., 22.)).length();
    firs(s, half, 520, 24., lo, |p| yard(p) > 1.15);
    for i in 0..s.steps(1500, 640, 130) {
        let u = Vec2::new(2. * odd(i + 91) - 1., 2. * odd(i + 1991) - 1.);
        let p = u * Vec2::new(112., 92.);
        if yard(p) < 0.92 || u.length() > 0.95 {
            continue;
        }
        let y = lo(p);
        let h = 2.4 + 1.6 * odd(i + 2991);
        let c = mix([112, 162, 72], [152, 182, 92], odd(i + 3991));
        s.post(
            c,
            p,
            &[(0.12, y - 0.2), (0.62, y + 0.6 * h), (0., y + h)],
            4,
        );
    }
    for (i, (x, z, k)) in [
        (-22., 6., 1.),
        (-19., 8., 0.4),
        (30., 10., 1.),
        (12., -12., 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        panda(s, p, 1.1 + 1.9 * i as f32, lo(p), k);
    }
    if phase == "quiet" {
        return;
    }
    let up = phase == "station";
    for (i, x) in [-10., 0., 10.].into_iter().enumerate() {
        let y = lo(Vec2::new(x, 0.));
        if up {
            cottage(
                s,
                [[172, 142, 106], [112, 118, 122]],
                [x, -3., 8.4, 5.],
                y + 0.3,
                2.7,
            );
        } else {
            s.broken([152, 132, 108], [x, -3., 8.4, 5.], y - 0.2, 1.5);
            let p = Vec2::new(x + 1., -2.);
            s.boulder([92, 132, 62], p, y + 0.9, 1.3 + 0.2 * i as f32);
        }
    }
    if up {
        folk(s, &[(-3., 6.), (3., 5.), (14., 6.)], lo(Vec2::new(0., 6.)));
        // It's a wireless. The panda's wearing the other end, and goes to sleep on it.
        let p = Vec2::new(20., -2.);
        s.rod(SOOT, point(p, lo(p)), point(p, lo(p) + 8.), 0.08);
        for k in 0..4 {
            let y = lo(p) + 5. + 0.8 * k as f32;
            s.rod(
                SOOT,
                Vec3::new(p.x - 1., y, p.y),
                Vec3::new(p.x + 1., y, p.y),
                0.04,
            );
        }
    }
}

/// Sitting up, having its dinner. It's always having its dinner.
fn panda(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    let ink = [44, 42, 46];
    s.placed(p, turn, |s| {
        s.boulder(LIME, Vec2::ZERO, lo + 0.62 * k, 0.72 * k);
        s.boulder(ink, Vec2::new(0.1 * k, 0.), lo + 1.12 * k, 0.5 * k);
        s.boulder(LIME, Vec2::new(0.24 * k, 0.), lo + 1.56 * k, 0.44 * k);
        for z in [-1., 1.] {
            s.boulder(
                ink,
                Vec2::new(0.16 * k, 0.33 * z * k),
                lo + 1.96 * k,
                0.14 * k,
            );
            s.boulder(
                ink,
                Vec2::new(0.62 * k, 0.17 * z * k),
                lo + 1.6 * k,
                0.09 * k,
            );
            s.beam(
                ink,
                Vec3::new(0.2 * k, lo + 1.1 * k, 0.4 * z * k),
                Vec3::new(0.8 * k, lo + 1. * k, 0.1 * z * k),
                0.14 * k,
            );
            s.beam(
                ink,
                Vec3::new(0.3 * k, lo + 0.24 * k, 0.4 * z * k),
                Vec3::new(1. * k, lo + 0.2 * k, 0.5 * z * k),
                0.18 * k,
            );
        }
        s.rod(
            [132, 172, 82],
            Vec3::new(0.8 * k, lo + 0.8 * k, 0.),
            Vec3::new(0.7 * k, lo + 1.9 * k, 0.1),
            0.04 * k,
        );
    });
}

/// Dalongtan, in Shennongjia: golden monkeys, and a stream, and a footprint nobody will own up to.
pub(super) fn monkeys(s: &mut Site) {
    let phase = s.phase.unwrap_or("base");
    let half = [170., 150.];
    let river = [
        (-170., 34., 3.6),
        (-60., 52., 4.),
        (30., 38., 4.),
        (170., 66., 4.4),
    ];
    let high = |p: Vec2| {
        2. + 58. * ease(10., -130., p.y)
            + 22. * ease(70., 140., p.y)
            + 2.4 * ease(0., 9., along(p, &river))
            + 1.5 * wobble(p, 0.07, 0.08)
    };
    ground(s, half, [124, 110], high, |p, _, _| {
        if along(p, &river) < 0. {
            return mix(
                [122, 166, 158],
                [226, 236, 230],
                0.3 + 0.7 * wobble(p, 0.4, 0.5),
            );
        }
        mix(
            [112, 132, 66],
            [152, 142, 82],
            0.5 + 0.6 * wobble(p, 0.09, 0.08),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let glade = |p: Vec2| ((p - Vec2::new(0., 14.)) / Vec2::new(46., 17.)).length();
    firs(s, half, 380, 22., lo, |p| {
        glade(p) > 1.1 && along(p, &river) > 3. && p.x < 30.
    });
    jungle(s, half, 560, [15., 0.], lo, |p| {
        glade(p) > 1.1 && along(p, &river) > 3. && p.x > 16.
    });
    // Two bare trees to sit in, so that you can see who's up there.
    for (x, z) in [(-14., 6.), (12., 4.)] {
        let p = Vec2::new(x, z);
        let y = lo(p);
        s.post(BARK, p, &[(0.6, y - 0.4), (0.3, y + 13.)], 7);
        for k in 0..5 {
            let v = Vec2::from_angle(1.3 * k as f32 + x);
            let up = y + 5. + 1.6 * k as f32;
            s.beam(BARK, point(p, up), point(p + 4.2 * v, up + 1.2), 0.17);
            monkey(
                s,
                p + 2.8 * v,
                1.3 * k as f32,
                up + 1.,
                if k % 3 == 2 { 0.6 } else { 1. },
            );
        }
    }
    for i in 0..5 {
        let p = Vec2::new(-8. + 4.4 * i as f32, 16. + 2. * (i % 2) as f32);
        monkey(s, p, 1.9 * i as f32, lo(p), 1.);
    }
    match phase {
        "wild" => {
            for i in 0..3 {
                let p = Vec2::new(-28. + 6. * i as f32, 20.);
                tent(s, [122, 132, 92], [p.x, p.y], lo(p));
            }
            folk(
                s,
                &[
                    (-20., 25.),
                    (-12., 26.),
                    (-6., 25.),
                    (2., 26.),
                    (10., 25.),
                    (18., 24.),
                ],
                lo(Vec2::new(0., 25.)),
            );
            // Whatever it is. It's behind the tree, and it's hoping.
            let p = Vec2::new(46., -8.);
            if s.near() {
                s.taper(
                    [122, 74, 48],
                    [p.x, p.y, 0.7, 0.5],
                    lo(p),
                    lo(p) + 1.7,
                    [0.8, 0.5],
                );
                s.boulder([122, 74, 48], p, lo(p) + 1.94, 0.3);
            }
        }
        "base" => {
            for (x, l) in [(-28., 9.), (30., 11.)] {
                let p = Vec2::new(x, 17.);
                cottage(
                    s,
                    [[182, 152, 112], [82, 92, 112]],
                    [p.x, p.y, l, 5.4],
                    lo(p) + 0.4,
                    2.8,
                );
            }
            folk(
                s,
                &[(-19., 22.), (4., 23.), (20., 22.)],
                lo(Vec2::new(4., 22.)),
            );
        }
        _ => {}
    }
}

/// Gold, with a blue face, and hardly any nose, so that it can't get cold.
fn monkey(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    let c = [222, 152, 66];
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., 0.5 * k, 0.5 * k],
            lo,
            lo + 0.8 * k,
            [0.36 * k, 0.4 * k],
        );
        s.boulder(c, Vec2::new(0.06 * k, 0.), lo + k, 0.24 * k);
        s.boulder(
            [132, 172, 212],
            Vec2::new(0.22 * k, 0.),
            lo + 0.98 * k,
            0.14 * k,
        );
        s.beam(
            tone(c, -26),
            Vec3::new(-0.2 * k, lo + 0.1, 0.),
            Vec3::new(-0.6 * k, lo - 0.5 * k, 0.1),
            0.07 * k,
        );
    });
}
