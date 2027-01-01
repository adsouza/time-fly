//! Hills, for looking out of and for looking into.
use super::*;

/// The yellow hill at Chemtou. They've put a king's thank-you on the top, and then they've sold the hill.
pub(super) fn chemtou(s: &mut Site) {
    let phase = s.phase.unwrap_or("church");
    let cut = phase != "shrine";
    let high = |p: Vec2| {
        let q = (p - Vec2::new(0., -14.)) / Vec2::new(84., 46.);
        let hill = 24. * ease(1., 0.16, q.length() + 0.05 * (5. * q.y.atan2(q.x)).sin());
        let dig = if cut {
            // A staircase for somebody enormous.
            let d = ease(13., 16., p.x) * ease(66., 62., p.x) * ease(-32., -29., p.y);
            let step = 3.4
                * ((29. - 0.5 * (p.y + 32.).max(0.)) / 3.4 - 3.)
                    .floor()
                    .max(0.);
            d * (hill - (step - 6.).clamp(0., hill))
        } else {
            0.
        };
        LOW + 0.6 + hill - dig.max(0.) + 0.5 * slow(p, 0.07) * ease(0.6, 1., q.length())
    };
    ground(s, [112., 96.], [128, 110], high, |p, y, steep| {
        let grass = mix([172, 162, 96], [146, 152, 86], 0.5 + 0.8 * slow(p, 0.07));
        let rock = mix([232, 186, 92], [216, 152, 82], 0.5 + 0.8 * slow(p, 0.16));
        if cut && p.x > 13. && p.x < 67. && p.y > -33. && y < LOW + 24. && p.y < 34. {
            return tone(rock, if steep > 1. { -16 } else { 8 });
        }
        mix(grass, rock, 1.3 * steep - 0.3)
    });
    let top = Vec2::new(0., -14.);
    let y = high(top);
    let c: Colour = [242, 206, 122];
    match phase {
        "shrine" | "quarry" => {
            s.block(tone(c, -8), [0., -14., 11.4, 7.4], y - 1.4, y + 1.2);
            s.block(c, [0., -14., 10., 6.], y + 1.1, y + 5.);
            s.block(tone(c, 8), [0., -14., 10.8, 6.8], y + 4.9, y + 5.5);
            s.block(c, [0., -14., 9., 5.2], y + 5.4, y + 8.8);
            for k in 0..6 {
                let x = -4. + 1.6 * k as f32;
                s.post(
                    tone(c, 8),
                    Vec2::new(x, -11.2),
                    &[(0.32, y + 5.4), (0.28, y + 8.8)],
                    7,
                );
            }
            s.block(tone(c, 8), [0., -14., 10.6, 6.6], y + 8.7, y + 9.6);
            s.patch(
                tone(c, -60),
                Vec3::new(0., y + 1.3, -10.96),
                Vec2::Y,
                [-1.1, 1.1],
                [0., 2.8],
            );
            for d in [-3., 3.] {
                s.post(
                    tone(c, -20),
                    Vec2::new(d, -10.9),
                    &[(0.8, y + 2.6), (0.7, y + 3.4), (0., y + 3.6)],
                    9,
                );
            }
        }
        _ => {
            s.block([216, 190, 132], [0., -14., 9., 14.], y - 1.4, y + 4.4);
            s.block([216, 190, 132], [0., -14., 5., 14.2], y + 4.2, y + 6.4);
            s.placed(top, 0.5 * PI, |s| {
                s.ridged(TILE, [0., 0., 15., 5.8], y + 6.3, 3.3)
            });
            for d in [-1., 1.] {
                s.block(tone(TILE, 6), [3.5 * d, -14., 2.6, 14.6], y + 4.3, y + 4.8);
            }
            door(s, [0., -7.], y, [1.6, 2.6]);
            folk(
                s,
                &[(-2., -3.), (1., -2.), (2., -4.)],
                high(Vec2::new(0., -3.)),
            );
        }
    }
    if phase == "quarry" {
        for i in 0..9 {
            let p = Vec2::new(18. + 5. * (i % 9) as f32, 12. + 12. * odd(i));
            s.block(
                tone(c, (16. * odd(i)) as i32 - 8),
                [p.x, p.y, 3.2, 2.],
                high(p) - 0.2,
                high(p) + 1.8,
            );
            folk(s, &[(p.x + 2.3, p.y + 1.6)], high(p));
        }
        for i in 0..8 {
            // This one's for an emperor's floor. He won't look at it, he'll only walk on it.
            let z = 34. + 2.2 * i as f32;
            folk(s, &[(38.4, z), (41.6, z)], high(Vec2::new(40., z)));
        }
        let p = Vec2::new(40., 29.);
        s.block(c, [40., 29., 3., 7.], high(p) + 0.5, high(p) + 3.);
        for z in [26., 29., 32.] {
            s.rod(
                OAK,
                Vec3::new(38., high(p) + 0.3, z),
                Vec3::new(42., high(p) + 0.3, z),
                0.3,
            );
        }
    } else if phase == "shrine" {
        folk(
            s,
            &[(-3., -5.), (-1., -4.), (1., -5.), (3., -4.)],
            high(Vec2::new(0., -5.)),
        );
    } else {
        for i in 0..8 {
            let p = Vec2::new(20. + 40. * odd(i), 8. + 20. * odd(i + 20));
            s.block(
                tone(c, -14),
                [p.x, p.y, 2.8, 1.8],
                high(p) - 0.4,
                high(p) + 1.1,
            );
        }
    }
    for i in 0..26 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(100., 86.) * (0.66 + 0.2 * odd(i));
        bush(s, p, high(p), 4.6, i);
    }
}

/// Jebel Tebaga. It's the bottom of the sea, and it's been up here for ages.
pub(super) fn tebaga(s: &mut Site) {
    let hammer = s.phase == Some("hammer");
    let high = |p: Vec2| {
        let crest = -26. + 6. * (0.04 * p.x).sin();
        let d = p.y - crest;
        let ridge = ease(-26., -2., d) * ease(74., 2., d);
        let gully =
            4. * (0.16 * p.x + 0.5 * (0.07 * p.y).sin()).sin().max(0.) * ease(4., 20., d) * ridge;
        LOW + 0.6 + 30. * ridge - gully + 0.5 * slow(p, 0.07)
    };
    ground(s, [118., 104.], [118, 104], high, |p, y, steep| {
        let c = mix([206, 156, 112], [186, 132, 92], 0.5 + 0.8 * slow(p, 0.05));
        let k = (0.42 * y + 0.6 * slow(p, 0.03)).sin();
        let bed: Colour = if k > 0.2 {
            [222, 196, 156]
        } else {
            [172, 102, 76]
        };
        mix(c, bed, 1.8 * steep - 0.3)
    });
    // What used to live here. Sponges like cups, and some lilies that weren't flowers, and one sort of bug.
    for i in 0..s.steps(46, 30, 12) {
        let p = Vec2::new(-46. + 92. * odd(i), 16. + 36. * odd(i + 60));
        let (v, k) = (high(p), 0.7 + 0.8 * odd(i + 120));
        match i % 3 {
            0 => s.post(
                [232, 216, 186],
                p,
                &[
                    (0.24 * k, v - 0.3),
                    (0.5 * k, v + 0.7 * k),
                    (0.9 * k, v + 1.3 * k),
                ],
                8,
            ),
            1 => {
                for j in 0..s.steps(5, 3, 1) {
                    s.post(
                        [236, 222, 196],
                        p + Vec2::new(0.5 * j as f32, 0.2 * j as f32),
                        &[(0.3, v - 0.2), (0.3, v + 0.3)],
                        7,
                    );
                }
            }
            _ => s.boulder([216, 196, 162], p, v - 0.3, 0.9 * k),
        }
    }
    let p = Vec2::new(6., 44.);
    let v = high(p);
    s.boulder([196, 156, 122], p, v - 0.7, 2.6);
    if s.near() {
        // That's the bug. It's asleep, or it's been dead for two hundred and fifty million years.
        for j in 0..7 {
            let w = [1., 1.3, 1.3, 1.2, 1., 0.8, 0.5][j];
            s.block(
                [92, 76, 66],
                [p.x - 0.9 + 0.3 * j as f32, p.y, 0.26, w],
                v + 1.5,
                v + 2. + 0.05 * w,
            );
        }
    }
    if hammer {
        folk(
            s,
            &[(9.4, 45.), (11., 47.), (-20., 40.)],
            high(Vec2::new(10., 46.)),
        );
        let q = Vec2::new(24., 62.);
        tent(s, [226, 212, 176], q, high(q));
        s.block(
            [146, 112, 76],
            [17., 60., 2.4, 1.2],
            high(Vec2::new(17., 60.)) + 0.7,
            high(Vec2::new(17., 60.)) + 0.9,
        );
        for k in 0..4 {
            s.boulder(
                [216, 196, 162],
                Vec2::new(16.2 + 0.5 * k as f32, 60.),
                high(Vec2::new(17., 60.)) + 0.9,
                0.18,
            );
        }
    } else {
        let gazelle = Beast {
            coat: [216, 172, 116],
            size: [1., 0.8, 0.32],
            horns: 0.4,
        };
        for i in 0..8 {
            let p = Vec2::new(-24. + 7. * i as f32, 62. + 8. * odd(i));
            beast(s, gazelle, p, 5. * odd(i + 9), high(p));
        }
    }
    for i in 0..12 {
        let p = Vec2::new(-90. + 16. * i as f32, 66. + 12. * odd(i + 3));
        if (p / Vec2::new(118., 104.)).length() < 0.84 && p.x.abs() > 34. {
            thorn(s, p, high(p), 4. + odd(i));
        }
    }
}

/// The line at El Kef. Under it there's dinosaurs, and over it there aren't.
pub(super) fn kef(s: &mut Site) {
    let spike = s.phase == Some("spike");
    let face = |p: Vec2| p.y + 7. * (0.055 * p.x).sin() + 1.6 * (0.3 * p.x).sin();
    let high = |p: Vec2| {
        let d = face(p);
        LOW + 0.6 + 19. * ease(13., -7., d) + 5. * ease(-7., -70., d) + 0.4 * slow(p, 0.08)
    };
    ground(s, [104., 92.], [148, 130], high, |p, y, steep| {
        let soil = mix([176, 156, 112], [146, 146, 92], 0.5 + 0.8 * slow(p, 0.07));
        if steep < 0.35 {
            return soil;
        }
        // It dips a bit. It's had a long time to lean.
        let v = y - LOW - 0.05 * p.x;
        if (9.1..10.5).contains(&v) {
            [196, 92, 52]
        } else if (10.5..13.).contains(&v) {
            [86, 82, 84]
        } else if v < 9.1 {
            mix(
                [206, 200, 180],
                [186, 182, 166],
                0.5 + 0.5 * (1.6 * v).sin(),
            )
        } else {
            mix(
                [166, 162, 152],
                [182, 176, 160],
                0.5 + 0.5 * (1.6 * v).sin(),
            )
        }
    });
    let at = |x: f32, v: f32| {
        // Walk in from the front until it's that high.
        let mut z = 40.;
        while high(Vec2::new(x, z)) < v && z > -60. {
            z -= 0.1;
        }
        Vec3::new(x, v, z)
    };
    if spike {
        let p = at(2., LOW + 9.7);
        s.rod(
            [236, 196, 62],
            p - Vec3::new(0., 0., 0.6),
            p + Vec3::new(0., 0.1, 1.5),
            0.22,
        );
        s.post(
            [246, 212, 82],
            Vec2::new(p.x, p.z + 1.4),
            &[(0.5, p.y - 0.4), (0.5, p.y + 0.5)],
            8,
        );
        // Everybody wants to put a finger on it.
        for (k, x) in [-3., 0.4, 4.4, 8.].into_iter().enumerate() {
            let q = at(x, LOW + 7. + 0.4 * (k % 2) as f32);
            s.block(
                [186, 176, 152],
                [x, q.z + 0.5, 1.8, 1.8],
                q.y - 1.6,
                q.y + 0.1,
            );
            folk(s, &[(x, q.z + 0.6)], q.y + 0.1);
        }
        let b = Vec2::new(22., 30.);
        for d in [-1.5, 1.5] {
            s.rod(
                OAK,
                Vec3::new(b.x + d, high(b) - 0.3, b.y),
                Vec3::new(b.x + d, high(b) + 2.4, b.y),
                0.1,
            );
        }
        s.block(
            [72, 112, 146],
            [b.x, b.y, 3.6, 0.2],
            high(b) + 1.1,
            high(b) + 2.5,
        );
        folk(s, &[(20., 33.), (23., 34.)], high(b));
    } else {
        for i in 0..11 {
            let p = Vec2::new(-22. + 44. * odd(i), 26. + 16. * odd(i + 30));
            beast(s, SHEEP, p, 6. * odd(i + 60), high(p));
        }
        folk(s, &[(-26., 34.)], high(Vec2::new(-26., 34.)));
    }
    for i in 0..24 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 82.) * (0.6 + 0.28 * odd(i));
        if p.y > 46. || p.y < -22. {
            bush(s, p, high(p), 4.4, i);
        }
    }
}

/// Jugurtha's Table. The stairs are at `+z`.
pub(super) fn jugurtha(s: &mut Site) {
    let phase = s.phase.unwrap_or("sheep");
    let rim = |p: Vec2| {
        let q = (p - Vec2::new(0., -16.)) / Vec2::new(78., 38.);
        q.length() + 0.05 * (3. * q.y.atan2(q.x) + 1.).sin() + 0.02 * (9. * q.y.atan2(q.x)).sin()
    };
    let high = |p: Vec2| {
        let r = rim(p);
        LOW + 0.6
            + 15. * ease(1.9, 1.03, r)
            + 20. * ease(1.02, 0.94, r)
            + 2. * ease(0.9, 0.2, r)
            + 0.4 * slow(p, 0.08)
    };
    ground(s, [116., 102.], [148, 130], high, |p, _, steep| {
        let r = rim(p);
        if r < 0.95 {
            mix([196, 182, 126], [156, 156, 96], 0.5 + 0.8 * slow(p, 0.07))
        } else if steep > 1.3 {
            tone([216, 186, 142], (20. * (0.5 * p.x).sin()) as i32)
        } else {
            mix([142, 142, 86], [172, 156, 106], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let foot = {
        let mut z = 60.;
        while rim(Vec2::new(8., z)) > 1.03 {
            z -= 0.2;
        }
        z
    };
    let (lo, hi) = (high(Vec2::new(8., foot)), high(Vec2::new(8., foot - 7.)));
    let c: Colour = [206, 180, 138];
    for k in 0..22 {
        let t = k as f32 / 21.;
        s.block(
            tone(c, 6 * (k % 2)),
            [8., foot + 9. - 15. * t, 3.4, 0.9],
            lo - 3.5,
            lo - 1. + (hi - lo + 1.1) * t,
        );
    }
    // There's a door at the top of the stairs and that's the only one there is.
    for d in [-1., 1.] {
        s.block(c, [8. + 2.4 * d, foot - 7., 1.6, 2.2], hi - 1., hi + 4.2);
    }
    s.block(c, [8., foot - 7., 6.6, 2.2], hi + 3.2, hi + 4.8);
    let y = high(Vec2::new(0., -16.));
    match phase {
        "king" => {
            for i in 0..26 {
                let p = Vec2::new(-52. + 100. * odd(i), -38. + 34. * odd(i + 40));
                if rim(p) < 0.78 && (p - Vec2::new(8., foot - 10.)).length() > 9. {
                    if i % 3 == 0 {
                        tent(s, [206, 182, 142], p, high(p));
                    } else {
                        folk(s, &[(p.x, p.y), (p.x + 1.2, p.y + 0.6)], high(p));
                    }
                }
            }
            for i in 0..18 {
                let p = Vec2::new(-62. + 7.4 * i as f32, 72. + 5. * (i % 2) as f32);
                if p.x.abs() < 64. {
                    tent(s, [212, 92, 72], p, high(p));
                    folk(s, &[(p.x + 2.4, p.y - 3.)], high(p));
                }
            }
        }
        "senan" => {
            for (i, at) in [
                [-20., -24., 16., 12.],
                [0., -28., 12., 9.],
                [18., -22., 10., 12.],
            ]
            .into_iter()
            .enumerate()
            {
                let v = high(Vec2::new(at[0], at[1]));
                house(
                    s,
                    tone(c, 8 * i as i32 - 8),
                    at,
                    v,
                    [1., 6. - 1. * i as f32],
                );
            }
            s.block(c, [-29., -26., 5., 5.], y - 1., y + 9.);
            folk(
                s,
                &[(-10., -12.), (4., -14.), (8., foot - 10.), (-29., -20.)],
                high(Vec2::new(0., -12.)),
            );
        }
        _ => {
            for (i, at) in [
                [-20., -24., 16., 12.],
                [0., -28., 12., 9.],
                [18., -22., 10., 12.],
            ]
            .into_iter()
            .enumerate()
            {
                s.rooms_left(
                    tone(c, 8 * i as i32 - 8),
                    at,
                    [2, 2],
                    0.8,
                    [high(Vec2::new(at[0], at[1])) - 0.3, 1.8],
                );
            }
            for i in 0..18 {
                let p = Vec2::new(-34. + 70. * odd(i), -14. + 12. * odd(i + 30));
                if rim(p) < 0.8 {
                    beast(s, SHEEP, p, 6. * odd(i + 60), high(p));
                }
            }
            folk(
                s,
                &[(-8., -6.), (12., foot - 11.)],
                high(Vec2::new(-8., -6.)),
            );
            // A holy man's in here. People come up once a year and it isn't lonely.
            let v = high(Vec2::new(34., -18.));
            s.block(WHITE, [34., -18., 6., 6.], v - 0.8, v + 3.6);
            s.post(
                WHITE,
                Vec2::new(34., -18.),
                &[(2.6, v + 3.5), (2., v + 5.), (0., v + 6.)],
                10,
            );
            door(s, [34., -15.], v, [1.1, 2.]);
        }
    }
    for i in 0..30 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(102., 90.) * (0.66 + 0.2 * odd(i));
        if rim(p) > 1.3 && !(p.x.abs() < 66. && p.y > 64.) {
            bush(s, p, high(p), 4.4, i);
        }
    }
}

/// El Mekta: a hill that's mostly lunch.
pub(super) fn mekta(s: &mut Site) {
    let trench = s.phase == Some("trench");
    let heap = |p: Vec2| ((p - Vec2::new(0., 10.)) / Vec2::new(30., 20.)).length();
    let high = |p: Vec2| {
        let rock = 17. * ease(-20., -38., p.y + 4. * (0.06 * p.x).sin()) + 7. * ease(8., -18., p.y);
        let cut = if trench {
            2.6 * ease(2.6, 1.8, (p.x - 4.).abs()) * ease(30., 26., p.y) * ease(-6., -2., p.y)
        } else {
            0.
        };
        LOW + 0.6 + rock + 3.6 * ease(1., 0.3, heap(p)) - cut + 0.4 * slow(p, 0.08)
    };
    ground(s, [104., 92.], [118, 104], high, |p, _, steep| {
        let sand = mix([216, 176, 122], [196, 156, 106], 0.5 + 0.8 * slow(p, 0.06));
        let c = mix(sand, [132, 120, 110], ease(1.05, 0.8, heap(p)));
        if p.y < -14. {
            mix(c, [206, 182, 146], 1.4 * steep - 0.2)
        } else if trench && (p.x - 4.).abs() < 3.2 && heap(p) < 1. {
            [96, 84, 78]
        } else {
            c
        }
    });
    for i in 0..s.steps(260, 120, 30) {
        let a = Vec2::from_angle(TAU * odd(i)) * 0.96 * odd(i + 300).sqrt();
        let p = Vec2::new(0., 10.) + a * Vec2::new(30., 20.);
        if trench && (p.x - 4.).abs() < 2.8 {
            continue;
        }
        // Every one of these was somebody's pudding.
        s.boulder(
            if i % 4 == 0 {
                [176, 142, 112]
            } else {
                [242, 232, 212]
            },
            p,
            high(p) - 0.05,
            0.28 + 0.12 * odd(i + 600),
        );
    }
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    if trench {
        for (k, (x, z)) in [(4., 20.), (4., 12.), (4., 4.), (9., 16.), (10.4, 8.)]
            .into_iter()
            .enumerate()
        {
            folk(s, &[(x, z)], at(x, z));
            if k > 2 {
                s.block(
                    [176, 146, 106],
                    [x + 1.6, z, 1.2, 0.8],
                    at(x + 1.6, z),
                    at(x + 1.6, z) + 0.6,
                );
            }
        }
        s.post(
            [136, 122, 112],
            Vec2::new(20., 30.),
            &[
                (5., at(20., 30.) - 0.5),
                (1.6, at(20., 30.) + 2.6),
                (0., at(20., 30.) + 3.),
            ],
            11,
        );
        for (x, z) in [(-34., 40.), (-43., 38.)] {
            tent(s, WHITE, Vec2::new(x, z), at(x, z));
        }
        folk(s, &[(-30., 36.)], at(-30., 36.));
    } else {
        for (x, z) in [(-26., 34.), (-16., 40.), (30., 34.)] {
            hut(s, Vec2::new(x, z), at(x, z), 2.4);
        }
        s.boulder([232, 122, 52], Vec2::new(0., 33.), at(0., 33.), 0.6);
        for k in 0..9 {
            let v = Vec2::new(0., 33.) + 2.6 * Vec2::from_angle(TAU * k as f32 / 9.);
            folk(s, &[(v.x, v.y)], at(v.x, v.y));
        }
        folk(s, &[(8., 14.), (-9., 8.), (16., 24.)], at(8., 14.));
        // A stone person. Nobody's as good at it as they are, for thousands of miles.
        let v = at(7., 31.);
        s.post(
            [196, 172, 136],
            Vec2::new(7., 31.),
            &[
                (0.3, v - 0.1),
                (0.36, v + 0.6),
                (0.2, v + 0.8),
                (0.28, v + 1.1),
                (0., v + 1.3),
            ],
            7,
        );
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 80.) * (0.68 + 0.18 * odd(i));
        if p.y > -10. {
            thorn(s, p, high(p), 4.4 + 1.4 * odd(i));
        }
    }
}
