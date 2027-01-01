//! Four places where it's wet, and one of them's lit.
use super::*;
use timefly_landmarks_kit::world::falls::Fall;

/// A face in the rock, looking up. Two eyes, and it's just thought of something.
fn face_up(s: &mut Site, [x, z]: [f32; 2], y: f32, k: f32) {
    let c = [226, 214, 186];
    let n = s.steps(14, 10, 6);
    let mut ring = |cx: f32, cz: f32, r: f32| {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| Vec2::from_angle(TAU * i as f32 / n as f32));
            let at = |v: Vec2| Vec3::new(x + k * (cx + r * v.x), y, z + k * (cz + r * v.y));
            s.rod(c, at(a), at(b), 0.05 * k);
        }
    };
    ring(0., 0., 1.);
    ring(-0.36, -0.2, 0.2);
    ring(0.36, -0.2, 0.2);
    ring(0., 0.44, 0.24);
}

/// The carvings in the middle of the Río Plátano. The river runs along `+x`.
pub(super) fn carvings(s: &mut Site) {
    let phase = s.phase.unwrap_or("visit");
    let half = [170., 140.];
    let river = [
        (-170., -12., 19.),
        (-60., 6., 21.),
        (50., -4., 22.),
        (170., 14., 19.),
    ];
    let high = |p: Vec2| {
        let d = along(p, &river);
        1. + 5. * ease(0., 12., d)
            + 16. * ease(30., 90., d)
            + 1.2 * wobble(p, 0.08, 0.09) * ease(14., 30., d)
    };
    ground(s, half, [122, 100], high, |p, _, _| {
        let d = along(p, &river);
        if d < 0. {
            let riffle = wobble(p, 0.34, 0.6) - 0.72;
            mix(
                mix([112, 142, 112], [82, 112, 92], -0.06 * d),
                [226, 232, 222],
                2. * riffle,
            )
        } else if d < 6. {
            [202, 188, 152]
        } else {
            tone(FLOOR, (14. * wobble(p, 0.1, 0.12)) as i32)
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 640, 21., true, lo, |p| along(p, &river) > 9.);
    // The big ones are out in the middle, where you'd have to want to.
    let flat: [([f32; 2], f32, f32); 3] = [
        ([-14., 2.], 7., 3.4),
        ([4., -4.], 5.4, 2.8),
        ([18., 5.], 6.4, 3.8),
    ];
    for (i, ([x, z], r, h)) in flat.into_iter().enumerate() {
        s.post(
            tone([112, 108, 106], 6 * i as i32),
            Vec2::new(x, z),
            &[(r, 0.2), (1.04 * r, 0.5 * h), (0.8 * r, h), (0., h + 0.24)],
            11,
        );
    }
    for i in 0..s.steps(34, 24, 10) {
        let x = -120. + 7.2 * i as f32;
        let p = Vec2::new(x, 26. * odd(i + 5) - 13.);
        if along(p, &river) < 2.
            && flat
                .iter()
                .all(|(c, r, _)| p.distance(Vec2::from(*c)) > r + 2.)
        {
            s.boulder(
                tone([126, 122, 116], (i % 5) as i32 * 3),
                p,
                1.3,
                0.8 + 1.5 * odd(i + 65),
            );
        }
    }
    if phase != "quiet" && s.full() {
        face_up(s, [18.6, 4.], 4.06, 1.5);
        face_up(s, [15., 6.4], 4., 1.1);
        // A monkey, with a tail that goes round and round until it's used up.
        let c = [226, 214, 186];
        let [x, z, y] = [-15., 2., 3.66];
        let mut last = Vec3::new(x + 1.4, y, z);
        for i in 1..26 {
            let r = 1.4 * (1. - i as f32 / 30.);
            let v = r * Vec2::from_angle(0.6 * i as f32);
            let next = Vec3::new(x + v.x, y, z + v.y);
            s.rod(c, last, next, 0.07);
            last = next;
        }
        for (a, b) in [
            ((1.4, 0.), (3., -0.6)),
            ((3., -0.6), (3.4, 1.)),
            ((3., -0.6), (3.9, -1.3)),
            ((1.6, -0.2), (1.4, 1.5)),
        ] {
            let at = |(u, v): (f32, f32)| Vec3::new(x + u, y, z + v);
            s.rod(c, at(a), at(b), 0.08);
        }
        // This one's got a head at both ends. I don't know how it decides.
        let [x, z, y] = [4., -4.4, 3.04];
        for (a, b) in [
            ((-2.6, 0.), (2.6, 0.)),
            ((-2.6, 0.), (-3.4, -0.6)),
            ((-2.6, 0.), (-3.4, 0.5)),
            ((2.6, 0.), (3.4, -0.6)),
            ((2.6, 0.), (3.4, 0.5)),
            ((-1., 0.), (-1.2, 1.)),
            ((1., 0.), (1.2, 1.)),
        ] {
            let at = |(u, v): (f32, f32)| Vec3::new(x + u, y, z + v);
            s.rod(c, at(a), at(b), 0.09);
        }
    }
    for i in 0..5 {
        let at = Vec3::new(
            -40. + 15. * i as f32,
            20. + 5. * odd(i + 3),
            -20. + 24. * odd(i + 33),
        );
        glider(s, [[226, 62, 52], [92, 162, 82]][i % 2], at, 0.3, 1.2);
    }
    match phase {
        "carving" => {
            folk(s, &[(-13., 4.4), (-16., -1.)], 3.6);
            folk(s, &[(19.4, 7.2)], 4.);
            canoe(s, OAK, Vec2::new(-24., 9.), 0.3, &[]);
        }
        "visit" => {
            // Two to push at the front and one to steer at the back, and one in the middle who's no use at all.
            for (x, z) in [(-32., 8.), (34., -6.)] {
                canoe(
                    s,
                    OAK,
                    Vec2::new(x, z),
                    0.1,
                    &[(-2., 0.), (-0.4, 0.), (1.2, 0.), (2., 0.)],
                );
                if s.near() {
                    for u in [1.4, 2.3] {
                        s.rod(
                            OAK,
                            Vec3::new(x + u, 0.8, z + 0.7),
                            Vec3::new(x + u + 0.5, 4.4, z + 0.3),
                            0.04,
                        );
                    }
                }
            }
            folk(s, &[(6., -2.6)], 2.9);
        }
        _ => {}
    }
}

/// Tilupo, in Los Katíos: a hundred metres of it, all at once. Down's at `+z`.
pub(super) fn tilupo(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [210., 190.];
    let run = [(0., 24., 9.), (8., 80., 7.), (-12., 190., 8.)];
    let above = [(0., -4., 6.), (-10., -90., 6.), (14., -190., 6.)];
    let rim = |p: Vec2| -p.y + 0.0036 * p.x * p.x - 3. * (0.07 * p.x).sin();
    let high = |p: Vec2| {
        let d = rim(p);
        let bank = ease(0., 20., along(p, &run));
        1. + (7. * bank + 24. * ease(16., 110., p.x.abs()) * bank) * ease(-2., -40., d)
            + (100. + 3. * ease(0., 12., along(p, &above))) * ease(-4., 3., d)
    };
    let wet = |p: Vec2| along(p, if rim(p) > 2. { &above } else { &run }) < 0.6;
    ground(s, half, [126, 116], high, |p, y, steep| {
        if wet(p) && steep < 1. {
            mix(
                [132, 152, 132],
                [226, 232, 226],
                1. - 0.04 * (p.y - 6.).abs(),
            )
        } else if steep > 1.2 {
            // It's rock really. It's got so much on it that it's forgotten.
            mix(
                [96, 122, 66],
                [122, 108, 92],
                0.5 + 0.7 * wobble(p, 0.16, 0.2) + 0.2 * (0.2 * y).sin(),
            )
        } else {
            tone(FLOOR, (14. * wobble(p, 0.09, 0.08)) as i32)
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let farm = Vec2::new(66., 104.);
    let opened = phase == "farms";
    jungle(s, half, 720, 20., true, lo, |p| {
        !wet(p)
            && (rim(p) < -9. && along(p, &run) > 4. || rim(p) > 9. && along(p, &above) > 4.)
            && !(opened && p.distance(farm) < 30.)
    });
    for (x, w) in [(-3., 6.), (3., 7.)] {
        s.waterfall(Fall {
            lip: Vec3::new(x, 101.6, 3.6),
            out: Vec2::Y,
            wide: w,
            drop: 100.,
            throw: 7.,
        });
    }
    for i in 0..s.steps(22, 16, 8) {
        let p = Vec2::new(-22. + 44. * odd(i + 5), 12. + 28. * odd(i + 55));
        if along(p, &run) < 6. {
            s.boulder([112, 116, 102], p, 1.6, 1. + 1.8 * odd(i + 105));
        }
    }
    for i in 0..6 {
        let at = Vec3::new(
            -30. + 11. * i as f32,
            50. + 16. * odd(i + 3),
            40. + 30. * odd(i + 33),
        );
        glider(s, [236, 196, 62], at, 0.5, 1.2);
    }
    if opened {
        for (x, z) in [(54., 98.), (76., 104.)] {
            let p = Vec2::new(x, z);
            hut(s, [x, z, 8., 6.], lo(p) + 0.4, 2.4);
            folk(s, &[(x - 2., z + 6.)], lo(Vec2::new(x - 2., z + 6.)));
        }
        for i in 0..40 {
            // Bananas, in rows. They don't mind. They'd rather be told.
            let p = farm + Vec2::new(-14. + 4. * (i % 8) as f32, 8. + 3.2 * (i / 8) as f32);
            if s.full() {
                s.boulder([132, 172, 72], p, lo(p) + 1.6, 1.);
            }
        }
    }
    if phase == "park" {
        for (x, z) in [(-20., 62.), (-22., 63.), (-24., 66.)] {
            folk(s, &[(x, z)], lo(Vec2::new(x, z)));
        }
    }
}

/// A snail with stripes on. It's too big, or you'd never see it, and then I'd have told you for nothing.
fn snail(s: &mut Site, c: Colour, at: Vec3, k: f32) {
    let n = if s.near() { 12 } else { 7 };
    let p = Vec2::new(at.x, at.z);
    let bands = [
        (1., 0.),
        (0.94, 0.42),
        (0.78, 0.74),
        (0.46, 1.),
        (0.1, 1.14),
    ];
    for (i, w) in bands.windows(2).enumerate() {
        let stripe = [c, SOOT, LIME, c][i];
        let [(a, b), (d, e)] = [w[0], w[1]];
        s.post(
            stripe,
            p,
            &[(k * a, at.y + k * b), (k * d, at.y + k * e)],
            n,
        );
    }
    s.taper(
        [172, 152, 122],
        [at.x + 0.5 * k, at.z, 2.6 * k, 0.8 * k],
        at.y - 0.24 * k,
        at.y + 0.08 * k,
        [2.2 * k, 0.5 * k],
    );
    if s.near() {
        for z in [-0.2, 0.2] {
            let foot = at + k * Vec3::new(1.6, 0., z);
            s.rod(
                [172, 152, 122],
                foot,
                foot + k * Vec3::new(0.4, 0.6, z),
                0.05 * k,
            );
        }
    }
}

/// Taco Bay, in the Humboldt woods in Cuba. The way out to sea's at `-z`.
pub(super) fn snails(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [190., 160.];
    let bay = |p: Vec2| {
        let v = (p - Vec2::new(-10., -56.)) / Vec2::new(112., 58.);
        (v.length() - 1. - 0.08 * (5. * v.y.atan2(v.x)).sin()) * 60.
    };
    let high = |p: Vec2| {
        let d = bay(p);
        1. + 1.4 * ease(0., 8., d)
            + 34. * ease(22., 130., d)
            + 1.4 * wobble(p, 0.07, 0.08) * ease(10., 40., d)
    };
    ground(s, half, [128, 108], high, |p, _, _| {
        let d = bay(p);
        if d < 0. {
            mix([122, 162, 132], [62, 112, 122], -0.04 * d)
        } else {
            // The ground's red. It's got nickel in, and somebody's bound to want it.
            mix(
                [112, 132, 72],
                [172, 92, 62],
                1.6 * wobble(p, 0.06, 0.07) - 0.5,
            )
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let glade = Vec2::new(8., 26.);
    jungle(s, half, 760, 14., true, lo, |p| {
        bay(p) > 10. && p.distance(glade) > 17.
    });
    for i in 0..s.steps(80, 54, 24) {
        // Mangroves, all round the edge, paddling.
        let a = TAU * i as f32 / 80.;
        let p = Vec2::new(-10., -56.)
            + Vec2::new(112., 58.) * Vec2::from_angle(a) * (1.02 + 0.08 * (5. * a).sin());
        if (p / Vec2::from(half)).length() > 0.78 {
            continue;
        }
        s.boulder(tone([76, 116, 66], (i % 4) as i32 * 4), p, LOW + 2.6, 2.4);
    }
    // They've all been painted by somebody different. There isn't a plain one.
    let g = lo(glade);
    let bough = [132, 112, 88];
    s.beam(
        bough,
        Vec3::new(8., g - 0.5, 26.),
        Vec3::new(8.6, g + 9., 26.),
        0.5,
    );
    s.beam(
        bough,
        Vec3::new(8.2, g + 2.4, 26.),
        Vec3::new(0., g + 3.2, 28.),
        0.24,
    );
    s.beam(
        bough,
        Vec3::new(8.4, g + 4.2, 26.),
        Vec3::new(16., g + 5.2, 28.6),
        0.24,
    );
    s.boulder(LEAF, Vec2::new(8.6, 26.), g + 11., 3.6);
    s.boulder(tone(LEAF, 10), Vec2::new(12.6, 27.4), g + 9.4, 2.4);
    let paint = [
        [242, 202, 62],
        [226, 112, 62],
        [122, 166, 82],
        [236, 226, 196],
        [152, 72, 52],
        [226, 142, 152],
    ];
    for i in 0..9 {
        let [a, b] = if i < 5 {
            [
                Vec3::new(7., g + 2.55, 26.3),
                Vec3::new(0.4, g + 3.15, 27.9),
            ]
        } else {
            [
                Vec3::new(9.6, g + 4.4, 26.4),
                Vec3::new(15.4, g + 5.1, 28.5),
            ]
        };
        let t = if i < 5 {
            i as f32 / 4.
        } else {
            (i - 5) as f32 / 3.
        };
        snail(s, paint[i % 6], a.lerp(b, t) + 0.34 * Vec3::Y, 0.42);
    }
    // A manatee: it's like a cushion that eats lettuce.
    if s.near() {
        for (x, z, t) in [(-20., -26., 0.3), (-14., -24., 0.6)] {
            s.placed(Vec2::new(x, z), t, |s| {
                s.taper(
                    [132, 126, 122],
                    [0., 0., 3.2, 1.4],
                    LOW - 0.4,
                    LOW + 0.6,
                    [1.9, 0.5],
                );
                s.taper(
                    [132, 126, 122],
                    [1.9, 0., 0.9, 0.9],
                    LOW - 0.4,
                    LOW + 0.36,
                    [0.5, 0.4],
                );
            });
        }
    }
    if matches!(phase, "quiet" | "last") {
        // The great big woodpecker. It's knocking, and somebody's got to be in.
        let p = Vec2::new(24., 22.);
        let y = lo(p);
        s.post([152, 142, 126], p, &[(0.6, y - 0.4), (0.4, y + 13.)], 7);
        if s.near() {
            for (z, h) in
                [(0., 9.), (0.1, 6.4)]
                    .into_iter()
                    .take(if phase == "last" { 1 } else { 2 })
            {
                let x = p.x - 0.72;
                s.block([36, 34, 40], [x, p.y + z, 0.36, 0.4], y + h, y + h + 0.9);
                s.block(LIME, [x - 0.16, p.y + z, 0.08, 0.3], y + h, y + h + 0.44);
                s.block(
                    [206, 42, 42],
                    [x, p.y + z, 0.3, 0.26],
                    y + h + 0.9,
                    y + h + 1.2,
                );
                s.rod(
                    LIME,
                    Vec3::new(x + 0.1, y + h + 1., p.y + z),
                    Vec3::new(x + 0.5, y + h + 1., p.y + z),
                    0.05,
                );
            }
        }
    }
    match phase {
        "last" => folk(
            s,
            &[(14., 34.), (16., 35.), (12., 36.)],
            lo(Vec2::new(14., 35.)),
        ),
        "park" => {
            folk(
                s,
                &[(3., 32.), (5., 33.), (11., 33.)],
                lo(Vec2::new(6., 33.)),
            );
            launch(
                s,
                [72, 132, 162],
                Vec2::new(6., -8.),
                0.4,
                LOW,
                &[(0., 0.), (1.2, 0.), (-1.2, 0.)],
            );
        }
        _ => {}
    }
}

/// Cabo Cruz: the corner of Cuba, with a lamp on. The sea's at `+z`.
pub(super) fn light(s: &mut Site) {
    let phase = s.phase.unwrap_or("lit");
    let half = [180., 150.];
    let edge = |p: Vec2| 34. - p.y + 5. * (0.06 * p.x).sin() + 2. * (0.17 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        // It goes up in steps. Each one was the beach, for a bit.
        2.6 * ease(0., 4., d) + 5. * ease(76., 82., d) + 6. * ease(112., 119., d)
    };
    ground(s, half, [126, 106], high, |p, _, steep| {
        let d = edge(p);
        if d < 0. {
            let reef = (0.24 * (d + 52.)).powi(2);
            let sea = mix([112, 196, 186], [36, 112, 142], -0.022 * d);
            mix(sea, LIME, 1. - reef - 0.4 * (0.4 * p.x).sin().abs())
        } else if d < 9. || steep > 0.8 {
            tone([162, 154, 138], (16. * wobble(p, 0.5, 0.6)) as i32)
        } else {
            mix(
                [146, 152, 86],
                [196, 182, 142],
                0.4 + 0.7 * wobble(p, 0.1, 0.12),
            )
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.1;
    let homes = matches!(phase, "lit" | "now");
    jungle(s, half, 430, 6., true, lo, |p| {
        edge(p) > 14. && !(homes && p.y > -30. && p.x.abs() < 70.)
    });
    for i in 0..8 {
        let p = Vec2::new(-60. + 15. * i as f32, 28. + 2. * odd(i + 5));
        bird(s, [142, 122, 104], p, 0.7 * i as f32, lo(p) - 0.2, 1.1);
    }
    let g = lo(Vec2::ZERO);
    let stone = [212, 198, 168];
    if homes {
        // It's thirty-two metres, and it's got nothing on. It says stone's enough.
        s.post(
            stone,
            Vec2::ZERO,
            &[
                (4.2, g - 0.6),
                (4.2, g + 1.4),
                (3.3, g + 1.5),
                (2.5, g + 25.),
                (3.4, g + 26.2),
                (3.4, g + 26.7),
            ],
            20,
        );
        s.post(
            [142, 152, 156],
            Vec2::ZERO,
            &[(1.7, g + 26.6), (1.7, g + 27.6)],
            12,
        );
        s.post(
            [232, 226, 172],
            Vec2::ZERO,
            &[(1.5, g + 27.5), (1.5, g + 29.8)],
            12,
        );
        s.post(
            [142, 152, 156],
            Vec2::ZERO,
            &[
                (2., g + 29.7),
                (1.3, g + 31.),
                (0.2, g + 31.8),
                (0., g + 32.4),
            ],
            12,
        );
        for i in 0..12 {
            let v = Vec2::from_angle(TAU * i as f32 / 12.);
            s.rod(
                [142, 152, 156],
                point(1.62 * v, g + 27.5),
                point(1.62 * v, g + 29.8),
                0.07,
            );
            s.rod(
                [142, 152, 156],
                point(3.2 * v, g + 26.6),
                point(3.2 * v, g + 27.7),
                0.05,
            );
        }
        for i in 0..5 {
            let y = g + 4. + 4.4 * i as f32;
            let r = 3.3 - 0.8 * (y - g - 1.5) / 23.5;
            pane(s, SOOT, Vec3::new(0., y, r - 0.06), Vec2::Y, [0.7, 1.3]);
        }
        pane(s, OAK, Vec3::new(0., g, 4.18), Vec2::Y, [1.2, 2.2]);
        // The people who mind it. One of them's always up.
        cottage(
            s,
            [[232, 222, 196], [172, 92, 66]],
            [-15., -4., 12., 8.],
            g + 0.3,
            3.4,
        );
        cottage(
            s,
            [[232, 222, 196], [172, 92, 66]],
            [15., -4., 12., 8.],
            g + 0.3,
            3.4,
        );
    }
    match phase {
        "named" => {
            // It's only somebody going past. He's written it down.
            s.placed(Vec2::new(40., 92.), 0.2, |s| {
                s.taper(
                    [112, 82, 58],
                    [0., 0., 15., 4.4],
                    LOW - 0.6,
                    LOW + 2.,
                    [18., 5.6],
                );
                for (x, h) in [(-5., 9.), (1., 14.), (6., 10.)] {
                    s.beam(OAK, Vec3::new(x, LOW, 0.), Vec3::new(x, LOW + h, 0.), 0.16);
                    s.block(
                        LIME,
                        [x + 0.4, 0., 0.24, 0.42 * h],
                        LOW + 0.4 * h,
                        LOW + 0.9 * h,
                    );
                }
            });
            folk(s, &[(-10., 26.), (-12., 25.)], lo(Vec2::new(-11., 25.)));
            canoe(s, OAK, Vec2::new(-16., 44.), 0.4, &[(0., 0.)]);
        }
        "lit" | "now" => {
            let n = if phase == "now" { 12 } else { 5 };
            for i in 0..n {
                let p = Vec2::new(
                    -66. + 12. * (i % 12) as f32 + 6. * f32::from(i > 5),
                    -20. - 4. * (i % 2) as f32,
                );
                let c = [[132, 176, 186], [232, 202, 132], [222, 152, 132]][i % 3];
                cottage(
                    s,
                    [
                        if phase == "now" { c } else { [156, 132, 102] },
                        if phase == "now" {
                            [186, 172, 152]
                        } else {
                            THATCH
                        },
                    ],
                    [p.x, p.y, 7., 5.4],
                    lo(p) + 0.2,
                    2.6,
                );
            }
            for i in 0..4 {
                canoe(
                    s,
                    [[72, 132, 172], [226, 212, 172]][i % 2],
                    Vec2::new(-46. + 13. * i as f32, 48. + 3. * (i % 2) as f32),
                    0.5 * i as f32,
                    &[],
                );
            }
            folk(
                s,
                &[(8., 12.), (10., 13.), (-22., 10.)],
                lo(Vec2::new(0., 12.)),
            );
        }
        _ => {}
    }
}
