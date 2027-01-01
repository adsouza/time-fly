//! Five wet places. One of them's got somebody living in a rock, and one of them's sometimes not wet.
use super::*;

/// The Shaman Rock, on Olkhon, in Baikal. There's a cave that goes in one side and out of the other.
pub(super) fn shaman(s: &mut Site) {
    let phase = s.phase.unwrap_or("posts");
    let half = [210., 190.];
    let rocks = [
        (Vec2::new(-4., -52.), 30., 24.),
        (Vec2::new(-50., -76.), 41., 29.),
    ];
    let shore = |p: Vec2| {
        let bank = p.y - 34. - 11. * (0.03 * p.x + 0.6).sin() + 0.1 * p.x;
        let neck = (17. - (p.x - 6.).abs()).min(p.y + 56.);
        bank.max(neck)
    };
    let stone = |p: Vec2| {
        rocks
            .iter()
            .map(|&(at, h, r)| {
                let v = p - at;
                let a = v.y.atan2(v.x);
                let q =
                    v.length() / (r * (1. + 0.13 * (5. * a).sin() + 0.08 * (9. * a + 1.).sin()));
                h * (1. - q.powf(1.7))
                    + 2.2 * wobble(p, 0.4, 0.37) * ease(0.3, 0.6, q) * ease(1., 0.8, q)
            })
            .fold(0., f32::max)
    };
    let high = |p: Vec2| {
        let bank = 5.4 * ease(-3., 12., shore(p)) + 9. * ease(20., 130., shore(p));
        2. + bank.max(stone(p))
    };
    ground(s, half, [170, 154], high, |p, _, steep| {
        if stone(p) > 0.5 {
            // Orange, where it's got lichen on. It's been a lot of trouble over how it looks.
            let c = mix(
                [196, 184, 168],
                [206, 142, 84],
                0.4 + 0.8 * wobble(p, 0.23, 0.31),
            );
            return tone(c, -(12. * steep.min(2.)) as i32);
        }
        let d = shore(p);
        if d < 0. {
            return mix([112, 176, 178], [42, 92, 128], -d / 26.);
        }
        mix([214, 196, 152], [162, 152, 98], d / 13.)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // The door. You can see right through, if you're let.
    let mouth = Vec2::new(-1., -33.6);
    s.boulder([46, 40, 40], mouth, high(mouth) - 0.3, 2.5);
    for i in 0..s.steps(26, 20, 12) {
        let p = Vec2::new(-150. + 300. * odd(i + 3), 88. + 60. * odd(i + 303));
        s.post(
            [86, 112, 66],
            p,
            &[
                (0.4, lo(p) - 0.4),
                (0.3, lo(p) + 3.),
                (2.7, lo(p) + 3.4),
                (0., lo(p) + 9. + 3. * odd(i + 603)),
            ],
            6,
        );
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "shaman" => {
            fire(s, Vec2::new(8., 30.), y(8., 30.));
            folk(s, &[(8., 26.)], y(8., 26.));
            folk(
                s,
                &[(2., 58.), (6., 60.), (10., 59.), (15., 60.)],
                y(8., 59.),
            );
        }
        "lamas" => {
            folk(s, &[(4., 10.), (5., 14.), (4., 18.), (5., 22.)], y(5., 16.));
            for i in 0..3 {
                let p = Vec2::new(40. + 10. * i as f32, 76.);
                ger(s, p, lo(p));
            }
        }
        "posts" => {
            const RAGS: [Colour; 5] = [
                [52, 106, 176],
                [236, 232, 220],
                [214, 62, 52],
                [232, 190, 62],
                [62, 142, 86],
            ];
            for i in 0..11 {
                let p = Vec2::new(-32. + 6.4 * i as f32, 64.);
                let q = lo(p);
                for k in 0..7 {
                    let r = 0.34 - 0.02 * k as f32;
                    let [a, b] = [k, k + 1].map(|k| q - 0.3 + 0.62 * k as f32);
                    s.post(RAGS[(i + k) % 5], p, &[(r, a), (r, b)], 7);
                }
                s.post(OAK, p, &[(0.34, q + 4.), (0., q + 4.8)], 7);
            }
            folk(
                s,
                &[(-14., 70.), (-4., 71.), (9., 70.), (20., 72.), (31., 70.)],
                y(9., 70.),
            );
        }
        _ => {}
    }
}

/// A small fire, being asked something.
fn fire(s: &mut Site, p: Vec2, lo: f32) {
    for k in 0..5 {
        let v = Vec2::from_angle(1.257 * k as f32);
        s.rod(OAK, point(p + 0.9 * v, lo), point(p, lo + 0.7), 0.09);
    }
    s.post([236, 142, 52], p, &[(0.4, lo + 0.2), (0., lo + 1.5)], 6);
}

/// The Torey lakes, in Dauria. They go away for years at a time, and don't leave a note.
pub(super) fn torey(s: &mut Site) {
    let phase = s.phase.unwrap_or("dry");
    let half = [250., 230.];
    let full = phase != "dry";
    let hill = |p: Vec2| {
        let q = (p - Vec2::new(-20., -10.)) / Vec2::new(96., 62.);
        let a = q.y.atan2(q.x);
        (1. + 0.12 * (3. * a).sin() + 0.06 * (7. * a).sin() - q.length()) * 70.
    };
    let high = |p: Vec2| {
        1.8 + 3.4 * ease(-4., 12., hill(p))
            + 17. * ease(6., 66., hill(p))
            + if full {
                0.
            } else {
                0.5 * wobble(p, 0.04, 0.05)
            }
    };
    ground(s, half, [130, 120], high, |p, _, _| {
        let d = hill(p);
        let bed = if full {
            mix([132, 172, 172], [72, 122, 152], -d / 60.)
        } else {
            // Salt in the middle, and grass coming down to see where the water went.
            mix(
                [152, 152, 92],
                [226, 220, 206],
                (-d - 14.) / 60. + 0.5 * wobble(p, 0.06, 0.05),
            )
        };
        mix(
            bed,
            mix(STEPPE, [172, 156, 102], 0.5 + 0.6 * wobble(p, 0.09, 0.1)),
            0.3 * d + 0.4,
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    if full {
        let edge = |p: Vec2| (-16. ..1.5).contains(&hill(p));
        tufts(
            s,
            half,
            [5200., 2.1],
            [[142, 152, 82], [186, 172, 112]],
            lo,
            |p| edge(p) && wobble(p, 0.05, 0.07) > -0.1,
        );
        for i in 0..7 {
            // Cranes. They dance. It's not for anything.
            let p = Vec2::new(-64. + 15. * i as f32, 42. + 6. * (i % 2) as f32);
            let c = [[206, 206, 206], [172, 62, 56]];
            wader(s, c, p, if i % 2 == 0 { 0.6 } else { 3.6 }, lo(p), 1.6);
        }
        for i in 0..80 {
            let p = Vec2::new(-150. + 300. * odd(i + 13), 96. + 70. * odd(i + 313));
            if hill(p) < -18. {
                let c = [[176, 156, 132], LIME][usize::from(i % 3 == 0)];
                bird(s, c, p, TAU * odd(i + 613), lo(p) - 0.2, 1.1);
            }
        }
    } else {
        let c = [[212, 172, 122], [226, 196, 152]];
        let at = [Vec2::new(30., 110.), Vec2::new(96., 34.)];
        herd(s, c, at, 90, 0.2, lo, [1.1, 0.42, 0.5, 0.65]);
        for i in 0..5 {
            let p = Vec2::new(-90. + 26. * i as f32, 78.);
            wader(
                s,
                [[206, 206, 206], [172, 62, 56]],
                p,
                0.4 * i as f32,
                lo(p),
                1.6,
            );
        }
    }
    if phase == "reserve" {
        let p = Vec2::new(-20., 8.);
        cottage(
            s,
            [[186, 162, 122], [112, 128, 132]],
            [p.x, p.y, 9., 5.6],
            lo(p) + 0.5,
            2.7,
        );
        folk(s, &[(-10., 20.), (-7., 22.)], lo(Vec2::new(-9., 21.)));
    }
}

/// Korgalzhyn, in Kazakhstan: flamingos, further north than anybody told them they could be.
pub(super) fn flamingos(s: &mut Site) {
    let phase = s.phase.unwrap_or("reserve");
    let half = [230., 210.];
    let shore = |p: Vec2| 52. + 16. * (0.028 * p.x).sin() + 7. * (0.07 * p.x + 1.).sin() - p.y;
    let bar = |p: Vec2| 1. - ((p - Vec2::new(10., 6.)) / Vec2::new(64., 15.)).length();
    let high = |p: Vec2| 1.8 + 4.6 * ease(4., -40., shore(p)) + 0.9 * ease(0., 0.3, bar(p));
    ground(s, half, [130, 118], high, |p, _, _| {
        let d = shore(p);
        if d > 0. {
            if bar(p) > 0.06 {
                return [196, 182, 156];
            }
            // It's pink because of the shrimps. So are they.
            let c = mix([152, 186, 186], [92, 142, 168], d / 120.);
            return mix(c, [226, 172, 166], 0.5 + bar(p));
        }
        mix(
            [206, 198, 172],
            mix(STEPPE, [182, 162, 102], 0.5 + 0.6 * wobble(p, 0.08, 0.1)),
            -d / 14.,
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    tufts(
        s,
        half,
        [5000., 2.2],
        [[152, 158, 92], [192, 176, 116]],
        lo,
        |p| (-6. ..8.).contains(&shore(p)) && wobble(p, 0.045, 0.02) > 0.,
    );
    let mud = [168, 152, 126];
    for i in 0..s.steps(90, 60, 30) {
        let u = Vec2::new(2. * odd(i + 23) - 1., 2. * odd(i + 523) - 1.);
        let p = Vec2::new(10., 6.) + u * Vec2::new(56., 11.);
        if bar(p) < 0.12 {
            continue;
        }
        // Each egg gets its own bucket of mud, the wrong way up.
        let y = lo(p);
        s.post(mud, p, &[(0.5, y - 0.2), (0.32, y + 0.44)], 7);
        if i % 3 == 0 && s.near() {
            s.boulder(LIME, p, y + 0.5, 0.14);
        }
    }
    let pink = [[238, 172, 172], [212, 82, 92]];
    for i in 0..230 {
        let u = Vec2::new(2. * odd(i + 33) - 1., 2. * odd(i + 833) - 1.);
        let p = Vec2::new(10., 6.) + u * Vec2::new(82., 32.);
        if shore(p) > 6. && u.length() < 1. {
            wader(s, pink, p, TAU * odd(i + 1633), lo(p) - 0.1, 1.5);
        }
    }
    for i in 0..9 {
        let k = i as f32;
        let at = Vec3::new(
            -60. + 7. * k,
            17. + (k - 4.).abs(),
            -50. - 4. * (k - 4.).abs(),
        );
        glider(s, pink[i % 2], at, 0.1, 1.9);
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "summer" => {
            for i in 0..4 {
                let p = Vec2::new(-50. + 12. * i as f32, 112. + 5. * (i % 2) as f32);
                ger(s, p, lo(p));
            }
            folk(
                s,
                &[(-40., 124.), (-30., 125.), (-12., 122.)],
                y(-28., 124.),
            );
            let at = [Vec2::new(60., 116.), Vec2::new(38., 18.)];
            herd(
                s,
                [[122, 76, 48], [66, 52, 46]],
                at,
                22,
                0.5,
                lo,
                [1.6, 0.6, 0.7, 0.8],
            );
        }
        "reserve" => {
            // Somewhere to stand and count them. You have to count the legs, and halve it.
            let p = Vec2::new(30., 96.);
            let q = lo(p);
            for (x, z) in [(-1.8, -1.8), (1.8, -1.8), (-1.8, 1.8), (1.8, 1.8)] {
                s.block(OAK, [p.x + x, p.y + z, 0.3, 0.3], q - 0.4, q + 8.4);
            }
            s.block(OAK, [p.x, p.y, 4.6, 4.6], q + 5.4, q + 5.7);
            s.ridged([112, 122, 122], [p.x, p.y, 5.4, 5.4], q + 8.3, 1.3);
            for k in [-0.4, 0.4] {
                s.rod(
                    OAK,
                    Vec3::new(p.x + k, q, p.y + 5.),
                    Vec3::new(p.x + k, q + 5.6, p.y + 2.3),
                    0.08,
                );
            }
            folk(s, &[(29., 95.), (31., 95.4)], q + 5.7);
            folk(s, &[(36., 102.), (40., 103.)], y(38., 102.));
        }
        _ => {}
    }
}

/// Bayanbulak: a river that keeps changing its mind, with swans on the bits it's finished with.
pub(super) fn swans(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [250., 220.];
    let bend: Vec<(f32, f32, f32)> = (0..=60)
        .map(|i| {
            let t = i as f32 / 60.;
            let a = 5. * PI * t;
            (
                -250. + 500. * t - 26. * (2. * a).sin(),
                -30. + 62. * a.sin(),
                4.6,
            )
        })
        .collect();
    let pools = [
        (Vec2::new(-110., 74.), 26.),
        (Vec2::new(20., 104.), 20.),
        (Vec2::new(96., -96.), 24.),
        (Vec2::new(-60., -112.), 22.),
    ];
    let pool = |p: Vec2| {
        pools
            .iter()
            .map(|&(at, r)| {
                let v = (p - at) / Vec2::new(1.6, 0.8);
                v.length() - r * (1. + 0.16 * (3. * v.y.atan2(v.x)).sin())
            })
            .fold(f32::MAX, f32::min)
    };
    let wet = |p: Vec2| along(p, &bend).min(pool(p));
    let rise = |p: Vec2| ease(-120., -170., p.y + 8. * (0.04 * p.x).sin());
    let high = |p: Vec2| {
        1.6 + 1.1 * ease(-1., 5., wet(p)) + 40. * rise(p) * (0.7 + 0.3 * (0.06 * p.x).sin())
    };
    ground(s, half, [180, 158], high, |p, y, _| {
        let d = wet(p);
        if d < 0. {
            // It's got the whole evening in it, if you come at the right time.
            return mix([142, 186, 206], [82, 136, 172], -d / 7.);
        }
        let c = mix(
            [122, 162, 72],
            [152, 168, 88],
            0.5 + 0.6 * wobble(p, 0.07, 0.09),
        );
        mix(c, [240, 243, 246], 0.09 * (y - 16.))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    tufts(
        s,
        half,
        [4400., 1.6],
        [[122, 148, 72], [172, 172, 98]],
        lo,
        |p| (0. ..4.).contains(&pool(p)),
    );
    for (i, (at, r)) in pools.into_iter().enumerate() {
        for k in 0..13 {
            let v = Vec2::from_angle(TAU * odd(99 * i + k)) * r * 0.7 * odd(99 * i + k + 50).sqrt();
            let p = at + v * Vec2::new(1.6, 0.8);
            let c = if k % 5 == 4 { [166, 158, 152] } else { WHITE };
            swan(s, c, p, TAU * odd(99 * i + k + 70), lo(p), 1.);
        }
    }
    for k in 0..7 {
        let t = (k as f32 - 3.).abs();
        let at = Vec3::new(-20. + 5. * k as f32, 24. - t, 30. - 3. * t);
        glider(s, WHITE, at, 0.3, 2.4);
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    if phase == "quiet" {
        return;
    }
    let c = [[238, 234, 224], [62, 54, 52]];
    let at = [Vec2::new(-20., 146.), Vec2::new(70., 12.)];
    herd(s, c, at, 60, 0.3, lo, [0.9, 0.5, 0.5, 0.3]);
    for i in 0..5 {
        let p = Vec2::new(68. + 11. * i as f32, 108. + 7. * (i % 2) as f32);
        ger(s, p, lo(p));
    }
    folk(s, &[(74., 119.), (84., 120.), (98., 119.)], y(84., 119.));
    if phase == "park" {
        // A long wooden path, so that nobody has to walk on anybody's bedroom.
        for i in 0..10 {
            let x = -52. + 8. * i as f32;
            let q = y(x, 78.);
            s.block(OAK, [x, 78., 8., 2.4], q + 0.3, q + 0.6);
            for z in [-1.1, 1.1] {
                s.block(OAK, [x, 78. + z, 0.14, 0.14], q - 0.3, q + 1.6);
            }
        }
        folk(
            s,
            &[
                (-48., 78.),
                (-40., 77.6),
                (-30., 78.4),
                (-16., 78.),
                (-2., 77.6),
            ],
            y(-20., 78.) + 0.6,
        );
    }
}

/// A swan, sitting on the water as if it's made of something that can't tip over.
fn swan(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., 0.9 * k, 0.5 * k],
            lo - 0.1,
            lo + 0.42 * k,
            [1.2 * k, 0.36 * k],
        );
        let line = [(0.42, 0.3), (0.62, 0.7), (0.52, 1.1), (0.78, 1.16)];
        for w in line.windows(2) {
            let [a, b] = [0, 1].map(|i| Vec3::new(w[i].0 * k, lo + w[i].1 * k, 0.));
            s.beam(c, a, b, 0.08 * k);
        }
        s.boulder(
            [232, 176, 62],
            Vec2::new(0.84 * k, 0.),
            lo + 1.12 * k,
            0.08 * k,
        );
    });
}

/// Tigrovaya Balka, on the Vakhsh. It means Tiger Gully. It was a very good name when they gave it.
pub(super) fn reeds(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [210., 190.];
    let lake: Vec<(f32, f32, f32)> = (0..=24)
        .map(|i| {
            let a = -0.35 + 3.84 * i as f32 / 24.;
            let w = 11. * (PI * i as f32 / 24.).sin() + 3.;
            (112. * a.cos(), 70. - 104. * a.sin(), w)
        })
        .collect();
    let high = |p: Vec2| {
        1.8 + 1.3 * ease(-2., 6., along(p, &lake))
            + 0.6 * wobble(p, 0.06, 0.07)
            + 22. * ease(-110., -160., p.y) * (0.7 + 0.3 * (0.05 * p.x).sin())
    };
    ground(s, half, [130, 118], high, |p, y, _| {
        if along(p, &lake) < 0. {
            return mix([112, 142, 122], [66, 108, 116], -along(p, &lake) / 9.);
        }
        let c = mix(
            [122, 136, 72],
            [172, 156, 102],
            0.5 + 0.6 * wobble(p, 0.09, 0.08),
        );
        mix(c, [206, 182, 138], 0.14 * (y - 7.))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let glade = |p: Vec2| ((p - Vec2::new(0., 46.)) / Vec2::new(44., 22.)).length();
    tufts(
        s,
        half,
        [8000., 4.2],
        [[132, 152, 76], [196, 178, 112]],
        lo,
        |p| (-1.5..26.).contains(&along(p, &lake)) && glade(p) > 1.,
    );
    jungle(s, half, 420, [11., 0.], lo, |p| {
        along(p, &lake) > 14. && glade(p) > 1.2 && p.y > -104.
    });
    for i in 0..5 {
        let p = Vec2::new(-28. + 11. * i as f32, 32. + 5. * (i % 2) as f32);
        deer(s, p, 0.8 * i as f32, lo(p), i % 2 == 0);
    }
    for i in 0..8 {
        let p = Vec2::new(-20. + 6. * i as f32, -30. + 4. * (i % 3) as f32);
        bird(s, [142, 104, 62], p, 2. * i as f32, lo(p) - 0.1, 0.9);
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "quiet" => {
            for (x, z, t) in [(20., 58., 2.6), (24., 54., 2.9)] {
                tiger(s, Vec2::new(x, z), t, y(x, z));
            }
        }
        "reserve" => {
            tiger(s, Vec2::new(36., 44.), 3., y(36., 44.));
            hut(s, y(-26., 56.));
            folk(s, &[(-26., 62.), (-22., 63.)], y(-24., 62.));
        }
        _ => {
            hut(s, y(-26., 56.));
            folk(
                s,
                &[(-26., 62.), (-10., 58.), (-6., 59.), (0., 58.)],
                y(-10., 59.),
            );
        }
    }
}

fn hut(s: &mut Site, lo: f32) {
    cottage(
        s,
        [[206, 192, 162], [142, 122, 96]],
        [-26., 54., 9., 5.4],
        lo + 0.4,
        2.7,
    );
}

/// A deer. If it's a boy it's got a coat stand on.
pub(in crate::world) fn deer(s: &mut Site, p: Vec2, turn: f32, lo: f32, boy: bool) {
    let c = [172, 116, 72];
    beast(s, c, p, turn, lo, [1.6, 0.52, 0.66], 0.8);
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.beam(
            c,
            Vec3::new(0.7, lo + 1.3, 0.),
            Vec3::new(1.1, lo + 1.9, 0.),
            0.13,
        );
        s.beam(
            c,
            Vec3::new(1.05, lo + 1.9, 0.),
            Vec3::new(1.45, lo + 1.78, 0.),
            0.1,
        );
        if boy {
            for z in [-1., 1.] {
                let [a, b, d] = [
                    Vec3::new(1.05, lo + 1.96, 0.08 * z),
                    Vec3::new(0.86, lo + 2.5, 0.42 * z),
                    Vec3::new(1.02, lo + 2.96, 0.5 * z),
                ];
                s.rod([196, 172, 136], a, b, 0.04);
                s.rod([196, 172, 136], b, d, 0.035);
                s.rod([196, 172, 136], a.lerp(b, 0.6), b + 0.36 * Vec3::X, 0.03);
            }
        }
    });
}
