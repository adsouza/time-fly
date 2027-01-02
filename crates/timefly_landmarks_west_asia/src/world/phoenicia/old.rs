//! Old stones. Some of them fell down and some of them are still thinking about it.
use super::*;

/// Menjez. All the temples in Lebanon are yellow, and this one's black. It's not sad. It's just from a volcano.
pub(super) fn menjez(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 74.];
    flat(s, half, 4., |p| {
        mix([126, 146, 76], [166, 152, 102], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 4.;
    let c = tone(BASALT, 8);
    let wall = [
        (0., -32., 42., 1.4),
        (-21., 0., 1.4, 64.),
        (21., 0., 1.4, 64.),
        (-13., 32., 16., 1.4),
        (13., 32., 16., 1.4),
    ];
    for r in wall {
        let r: [f32; 4] = r.into();
        if now {
            s.broken(c, r, y - 1., 2.);
        } else {
            s.block(c, r, y - 1., y + 4.6);
        }
    }
    s.block(tone(c, 12), [0., -7., 18., 30.], y - 1., y + 1.3);
    for i in 0..5 {
        s.block(
            tone(c, 16),
            [0., 8.5 + 0.7 * i as f32, 12., 0.74],
            y - 1.,
            y + 1.2 - 0.22 * i as f32,
        );
    }
    let lo = y + 1.3;
    let h = if now { 5. } else { 8.4 };
    for (i, r) in [
        (0., -17., 11.4, 1.1),
        (-5.2, -9., 1.1, 16.),
        (5.2, -9., 1.1, 16.),
        (-3.9, -1.4, 3.8, 1.4),
        (3.9, -1.4, 3.8, 1.4),
    ]
    .into_iter()
    .enumerate()
    {
        let r: [f32; 4] = r.into();
        s.block(
            tone(c, (i as i32 * 4) % 9),
            r,
            lo - 0.3,
            lo + if now && i == 2 { 3.4 } else { h },
        );
    }
    s.block(tone(c, 14), [0., -1.4, 4.4, 1.5], lo + 4.6, lo + h.max(5.6));
    for z in [4.4, 0.8] {
        columns::row(
            s,
            tone(c, 5),
            [Vec2::new(-7.6, z), Vec2::new(7.6, z)],
            if z > 4. { 6 } else { 2 },
            [lo, 8.2],
            0.42,
            !now,
        );
    }
    for k in [-1., 1.] {
        columns::row(
            s,
            tone(c, 5),
            [Vec2::new(7.6 * k, -19.), Vec2::new(7.6 * k, -2.4)],
            6,
            [lo, 8.2],
            0.42,
            !now,
        );
    }
    if !now {
        s.placed(Vec2::new(0., -7.2), 0.5 * PI, |s| {
            s.ridged([166, 92, 70], [0., 0., 26.6, 17.6], lo + 8.9, 4.2)
        });
        let line = [(-8.8, 0.), (0., 4.), (8.8, 0.)].map(Vec2::from);
        s.relief(
            tone(c, 9),
            Vec3::new(0., lo + 8.85, 6.14),
            Vec2::Y,
            &line,
            0.14,
        );
    }
    // An altar with a wheel on. It's for Nemesis. She comes round.
    s.block(tone(c, 18), [8., 20., 2., 2.], y - 0.5, y + 1.7);
    s.block(tone(c, 22), [8., 20., 2.4, 2.4], y + 1.6, y + 1.9);
    if s.near() {
        let at = Vec3::new(8., y + 0.9, 21.02);
        let round: Vec<_> = (0..9)
            .map(|i| 0.62 * Vec2::from_angle(TAU * i as f32 / 9.))
            .collect();
        s.relief(HONEY, at, Vec2::Y, &round, 0.08);
        for k in 0..3 {
            let a = PI * k as f32 / 3.;
            let d = Vec3::new(0.6 * a.cos(), 0.6 * a.sin(), 0.1);
            s.rod(c, at + d, at + Vec3::new(-d.x, -d.y, 0.1), 0.05);
        }
    }
    bits(s, BASALT, if now { 46 } else { 0 }, [0., 20., 36., 20.], y);
    crowd(s, if now { 3 } else { 20 }, [0., 21., 20., 14.], y);
    if now {
        for i in 0..11 {
            let p = Vec2::new(-34. - 16. * odd(i), -20. + 50. * odd(i + 30));
            beast(s, SHEEP, p, 6. * odd(i), y);
        }
    }
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * (37. + 10. * odd(i));
        if p.y < 24. {
            bush(
                s,
                p,
                if p.length() > 44. {
                    LOW + 2.
                } else {
                    LOW + 3.6
                },
                4.6 + 2.6 * odd(i),
                i,
            );
        }
    }
    bush(s, Vec2::new(-30., -30.), y, 15.4, 1);
}

/// The top of Mount Hermon. It's the highest temple there ever was. If you put it any higher there isn't any more hill.
pub(super) fn hermon(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 120.];
    let high = move |p: Vec2| {
        let r = p.length();
        let side = ease(117., 84., r);
        LOW + side
            * (4.
                + 20. * ease(92., 20., r + 8. * slow(p, 0.045))
                + 2.4 * slow(p, 0.07) * ease(26., 40., r))
    };
    ground(s, half, [96, 96], high, |p, y, steep| {
        let rock = mix([186, 166, 142], [146, 130, 114], 0.5 + 0.9 * slow(p, 0.08));
        let cold = slow(p, 0.05) + 0.02 * (y - LOW) - 0.5 * steep;
        mix(rock, [240, 242, 246], ease(0.25, 0.5, cold))
    });
    let y = LOW + 24.;
    let c: Colour = [206, 196, 180];
    // A ring of stones, and nobody knows which way to go round it.
    let n = s.steps(36, 28, 16);
    for i in 0..n {
        let at = |i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(20., 15.5);
        let bit = odd(i);
        if now && bit < 0.2 {
            continue;
        }
        let h = if now { 0.8 + 1.1 * bit } else { 2.6 };
        span(
            s,
            tone(c, (16. * bit) as i32 - 8),
            1.3,
            [at(i), at(i + 1)],
            [y - 3., y + h],
        );
    }
    s.placed(Vec2::new(4., 2.), 0.3, |s| {
        let h = if now { 1.8 } else { 4.6 };
        for (i, r) in [
            (0., -5., 11.5, 1.1),
            (0., 5., 11.5, 1.1),
            (-5.5, 0., 1.1, 9.),
            (5.5, -3.2, 1.1, 3.4),
            (5.5, 3.2, 1.1, 3.4),
        ]
        .into_iter()
        .enumerate()
        {
            let r: [f32; 4] = r.into();
            if now {
                s.broken(tone(c, (i as i32 * 4) % 9), r, y - 1., h);
            } else {
                s.block(tone(c, (i as i32 * 4) % 9), r, y - 1., y + h);
            }
        }
        if !now {
            s.block(tone(c, 9), [5.5, 0., 1.3, 3.2], y + 3.2, y + 4.7);
        }
    });
    if !now {
        // The stone with the writing on. It says, if you're going to swear, start here.
        let p = Vec2::new(-10., -7.);
        s.taper(
            tone(c, 12),
            [p.x, p.y, 1.3, 0.5],
            y - 0.5,
            y + 1.9,
            [1.1, 0.45],
        );
        for k in 0..5 {
            s.patch(
                [126, 112, 98],
                Vec3::new(p.x, y + 0.6 + 0.24 * k as f32, p.y + 0.28),
                Vec2::Y,
                [-0.4, 0.4],
                [0., 0.1],
            );
        }
        s.post(
            [112, 96, 86],
            Vec2::new(-8., 4.),
            &[(1.3, y - 0.5), (1.1, y + 0.9)],
            8,
        );
        s.post(
            [236, 146, 62],
            Vec2::new(-8., 4.),
            &[(0.8, y + 0.8), (0., y + 2.6)],
            6,
        );
    }
    crowd(s, if now { 3 } else { 12 }, [-6., 0., 12., 14.], y);
    for i in 0..s.steps(40, 24, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * (32. + 46. * odd(i));
        s.boulder(
            tone([172, 156, 138], (20. * odd(i)) as i32 - 10),
            p,
            high(p) - 0.6,
            1. + 1.7 * odd(i + 9),
        );
    }
    s.post(
        tone(c, -9),
        Vec2::new(-4., 8.),
        &[(1.6, y - 1.), (1., y + 2.4), (0.3, y + 5.)],
        7,
    );
}

/// Tripoli's castle. The crusaders started it, and then it was somebody else's, and then it was somebody else's. It didn't
/// mind. They all did the washing up.
pub(super) fn tripoli(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 150.];
    let hill = |p: Vec2| (p / Vec2::new(60., 88.)).length();
    let high = move |p: Vec2| {
        let side = ease(126., 100., p.x.abs()) * ease(146., 120., p.y.abs());
        LOW + side * (4. + 15. * ease(1.7, 1.02, hill(p) + 0.05 * slow(p, 0.05)))
    };
    ground(s, half, [90, 104], high, |p, _, steep| {
        let c = mix([196, 176, 136], [142, 150, 92], 0.5 + 0.9 * slow(p, 0.05));
        let slope = mix(c, [172, 152, 122], ease(0.3, 0.8, steep));
        mix([206, 186, 150], slope, ease(0.98, 1.16, hill(p)))
    });
    let y = LOW + 19.;
    let c: Colour = [214, 190, 148];
    // The outline is how it really goes. It goes wherever the last person wanted.
    let line: [[f32; 2]; 16] = [
        [7., -66.],
        [-34., -64.],
        [-46., -44.],
        [-37., -24.],
        [-36., 2.],
        [-30., 8.],
        [-16., 42.],
        [-10., 46.],
        [3., 67.],
        [18., 60.],
        [27., 57.],
        [37., 54.],
        [38., 32.],
        [40., 23.],
        [26., -14.],
        [20., -40.],
    ];
    let line = line.map(|[x, z]| Vec2::new(x + 1., z));
    let h = if now { 11. } else { 9. };
    for (i, &p) in line.iter().enumerate() {
        let q = line[(i + 1) % line.len()];
        span(
            s,
            tone(c, (i as i32 * 5) % 13 - 6),
            3.,
            [p, q],
            [y - 8., y + h],
        );
        s.merlons(tone(c, 6), [p, q], y + h, 2.4, [1.3, 1.1, 0.9]);
        if i % 2 == 0 {
            let out = (q - p).perp().to_angle();
            s.placed(p, out, |s| {
                s.taper(
                    tone(c, 7),
                    [0., 0., 11., 11.],
                    y - 9.,
                    y + h + 4.,
                    [10., 10.],
                );
                for k in [-1., 1.] {
                    s.light(
                        SHADE,
                        Vec3::new(5.1 * k, y + 0.6 * h, 0.),
                        Vec2::new(k, 0.),
                        [0.7, 2.4],
                        false,
                    );
                }
            });
        }
        for k in 1..3 {
            let m = p.lerp(q, k as f32 / 3.);
            let n = (q - p).normalize().perp();
            for d in [-1., 1.] {
                let at = Vec3::new(m.x + d * 1.54 * n.x, y + 0.55 * h, m.y + d * 1.54 * n.y);
                s.light(SHADE, at, d * n, [0.9, 1.7], true);
            }
        }
    }
    for (i, (x, z, l, w, h)) in [
        (-16., -46., 30., 16., 8.),
        (16., 30., 20., 34., 7.),
        (-18., -14., 18., 22., 9.),
        (8., -18., 14., 18., 6.),
    ]
    .into_iter()
    .enumerate()
    {
        if now || i < 2 {
            s.block(tone(c, -5 + 3 * i as i32), [x, z, l, w], y - 1., y + h);
            s.block(
                [196, 176, 142],
                [x, z, l - 1.4, w - 1.4],
                y + h - 0.05,
                y + h + 0.12,
            );
            s.light(
                SHADE,
                Vec3::new(x, y, z + 0.5 * w + 0.04),
                Vec2::Y,
                [2., 3.4],
                true,
            );
        }
    }
    // Eight sides. It was there first. They just built a castle round it and hoped it wouldn't mind.
    let p = Vec2::new(4., 4.);
    s.post(
        tone(c, -9),
        p,
        &[(6.4, y - 1.), (6.4, y + if now { 1.2 } else { 6. })],
        8,
    );
    if !now {
        s.dome_on(tone(c, 9), p.to_array(), y + 5.9, 5.6, 4.6);
    }
    for i in 0..30 {
        // And the town, all round the bottom, holding on.
        let a = TAU * i as f32 / 30.;
        let p = Vec2::from_angle(a) * Vec2::new(99., 124.) * (0.92 + 0.07 * (i % 2) as f32);
        if p.x > 74. && !now {
            continue;
        }
        let g = high(p);
        let h = if now {
            8. + 6. * odd(i)
        } else {
            4. + 2. * odd(i)
        };
        s.placed(p, a, |s| {
            s.block(
                tone([222, 204, 166], (i as i32 * 7) % 21 - 10),
                [0., 0., 12., 14.],
                g - 3.,
                g + h,
            );
            for f in 0..(h / 3.4) as usize {
                for k in [-4., 0., 4.] {
                    let y = g + 0.8 + 3.3 * f as f32;
                    for d in [-1., 1.] {
                        s.light(
                            SHADE,
                            Vec3::new(6.04 * d, y, k),
                            Vec2::new(d, 0.),
                            [1.1, 1.9],
                            f == 0,
                        );
                    }
                }
            }
        });
    }
    crowd(s, if now { 12 } else { 20 }, [2., -2., 20., 14.], y);
    let p = Vec2::new(-20., 14.);
    s.rod(OAK, point(p, y - 0.5), point(p, y + 20.), 0.16);
    s.block(
        if now { [206, 52, 52] } else { [226, 186, 72] },
        [p.x + 1.9, p.y, 3.6, 0.12],
        y + 17.4,
        y + 19.8,
    );
}

/// A clay thing with writing on.
const CLAY: Colour = [196, 152, 112];

/// Ugarit. They had thirty letters. Everybody else had hundreds and hundreds, and had to lie down after.
pub(super) fn ugarit(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [90., 84.], 5., |p| {
        let grass = mix([136, 156, 82], [186, 172, 116], 0.5 + 0.9 * slow(p, 0.05));
        if p.x.abs() < 50. && p.y.abs() < 42. {
            mix([206, 186, 148], grass, if now { 0.35 } else { 0. })
        } else {
            grass
        }
    });
    let y = LOW + 5.;
    let c: Colour = [214, 194, 154];
    // Rooms. Ninety, and I've been in all of them, and the king wasn't in any.
    let plan = [
        (-38., -28., 18., 20., 7.),
        (-18., -28., 20., 20., 9.),
        (4., -28., 22., 20., 7.),
        (30., -28., 28., 20., 8.),
        (-38., -4., 18., 24., 8.),
        (38., -4., 14., 24., 7.),
        (-38., 20., 18., 22., 7.),
        (-14., 24., 26., 16., 8.),
        (12., 24., 22., 16., 7.),
        (36., 22., 20., 22., 9.),
        (20., -6., 12., 18., 7.),
    ];
    for (i, (x, z, l, w, h)) in plan.into_iter().enumerate() {
        if now {
            rooms(
                s,
                tone(c, (i as i32 * 4) % 13 - 6),
                [x, z, l, w],
                y - 0.4,
                2.3,
            );
            s.broken(tone(c, -7), [x, z, l - 2., 1.], y - 0.4, 1.7);
            s.broken(tone(c, -7), [x + 0.1 * l, z, 1., w - 2.], y - 0.4, 1.5);
        } else {
            s.block(
                tone(c, (i as i32 * 4) % 13 - 6),
                [x, z, l, w],
                y - 1.,
                y + h,
            );
            s.block(
                [196, 172, 132],
                [x, z, l - 1.2, w - 1.2],
                y + h - 0.4,
                y + h + 0.06,
            );
            s.block(OAK, [x, z + 0.5 * w - 0.02, l - 0.4, 0.2], y + 3.4, y + 3.8);
            for k in -1..=1 {
                let at = Vec3::new(x + 0.28 * l * k as f32, y + 4.4, z + 0.5 * w + 0.04);
                s.light(SHADE, at, Vec2::Y, [1., 1.3], false);
            }
        }
    }
    // The front door, with two columns to go between, so you know you've arrived.
    for z in [3., 9.] {
        let p = Vec2::new(-47.6, z - 9.);
        s.post(
            tone(c, 12),
            p,
            &[(0.7, y - 0.5), (0.6, y + if now { 1.2 } else { 6. })],
            8,
        );
        s.block(tone(c, 12), [p.x, p.y, 2., 2.], y - 0.5, y + 0.7);
    }
    if !now {
        s.block(OAK, [-47.4, -3., 2., 12.], y + 5.9, y + 6.8);
        s.light(
            SHADE,
            Vec3::new(-47.04, y, -3.),
            -Vec2::X,
            [3.4, 4.6],
            false,
        );
    }
    // The back door, in the big wall. It's got a pointy roof. It goes underneath, which is the best sort.
    for (z, l) in [(-26., 36.), (26., 40.)] {
        let r = [-54., z, 4., l];
        if now {
            s.broken(tone(c, -9), r, y - 2., 4.);
        } else {
            s.block(tone(c, -9), r, y - 2., y + 8.);
        }
    }
    let line = [(-1.5, 0.), (-1.5, 2.2), (0., 5.), (1.5, 2.2), (1.5, 0.)].map(Vec2::from);
    s.block(tone(c, -5), [-55., 12., 7., 9.], y - 2., y + 6.6);
    s.relief(
        SHADE,
        Vec3::new(-58.52, y - 0.3, 12.),
        -Vec2::X,
        &line,
        0.08,
    );
    // The court with the pool in, and a letter, drying.
    let p = Vec2::new(-8., -4.);
    s.block(c, [p.x, p.y, 15., 9.], y - 1., y + 0.9);
    s.block(
        if now { [156, 152, 92] } else { [112, 166, 176] },
        [p.x, p.y, 13.4, 7.4],
        y + 0.7,
        y + 0.96,
    );
    if !now {
        for i in 0..7 {
            let q = Vec2::new(-20. + 4. * i as f32, 9.);
            s.block(OAK, [q.x, q.y, 3.6, 1.4], y + 0.7, y + 0.9);
            for k in [-0.8, 0., 0.8] {
                s.block(CLAY, [q.x + k, q.y, 0.6, 0.9], y + 0.88, y + 1.04);
            }
        }
    }
    crowd(s, if now { 5 } else { 24 }, [-8., 8., 36., 8.], y);
    for i in 0..s.steps(34, 24, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(67., 60.) * (0.96 + 0.1 * odd(i));
        if now || p.x > -56. {
            bush(s, p, LOW + 3.4, 4. + 2. * odd(i), i);
        }
    }
    bush(s, Vec2::new(56., 44.), LOW + 4.6, 13., 1);
}

/// Ebla. There was a library with seventeen thousand books in it, all made of mud. Then the palace caught fire. Everything
/// burned except the books. They got harder.
pub(super) fn ebla(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    let high = move |p: Vec2| {
        let side = ease(126., 96., p.x.abs()) * ease(116., 88., p.y.abs());
        let hill = 13.
            * ease(16., 44., p.x + 3. * slow(p, 0.05))
            * ease(84., 54., p.y.abs())
            * ease(120., 92., p.x);
        LOW + side * (4. + hill)
    };
    ground(s, half, [110, 100], high, |p, y, steep| {
        if y < LOW + 4.8 && p.x > -46. && p.x < 18. && p.y.abs() < 34. {
            return mix([222, 200, 160], [206, 180, 142], 0.5 + 0.8 * slow(p, 0.06));
        }
        let c = steppe(p);
        mix(c, [186, 146, 108], ease(0.3, 0.7, steep))
    });
    let y = LOW + 4.;
    let mud: Colour = [206, 166, 122];
    // The court, and the porch the king sat in, so he could see who was coming and be out.
    let wall = |s: &mut Site, i: usize, r: [f32; 4], h: f32| {
        let c = tone(mud, (i as i32 * 4) % 11 - 5);
        if now {
            s.broken(c, r, y - 1., 0.38 * h);
            s.block(
                [196, 184, 160],
                [r[0], r[1], r[2] + 0.3, r[3] + 0.3],
                y - 1.,
                y + 0.9,
            );
        } else {
            s.block(c, r, y - 1., y + h);
        }
    };
    wall(s, 0, [-12., -36., 64., 3.], 11.);
    wall(s, 1, [19., -14., 3., 42.], 13.);
    wall(s, 2, [19., 26., 3., 22.], 13.);
    let posts: Vec<_> = (0..8)
        .map(|i| Vec2::new(-38. + 6.4 * i as f32, -26.))
        .chain((0..6).map(|i| Vec2::new(9., -18. + 6.4 * i as f32)))
        .collect();
    for p in posts {
        s.block([176, 166, 146], [p.x, p.y, 1.5, 1.5], y - 0.5, y + 0.7);
        if !now {
            s.post(OAK, p, &[(0.5, y + 0.6), (0.42, y + 6.6)], 8);
        }
    }
    if !now {
        s.block([196, 172, 132], [-15., -30.6, 56., 10.4], y + 6.5, y + 7.3);
        s.block([196, 172, 132], [13.4, -1., 10., 46.], y + 6.5, y + 7.3);
    }
    s.block([222, 206, 172], [-12., -32.4, 6., 4.], y - 0.5, y + 0.9);
    s.block(
        if now { [206, 190, 156] } else { [176, 62, 62] },
        [-12., -33., 2., 1.6],
        y + 0.8,
        y + if now { 1.2 } else { 2.2 },
    );
    // The stairs, inside a tower, with shells stuck in the steps for showing off.
    let h = if now { 5. } else { 19. };
    for (x, z, l, w) in [
        (24., 11., 12., 1.8),
        (24., -1., 12., 1.8),
        (29.4, 5., 1.8, 13.),
    ] {
        s.block(tone(mud, 7), [x, z, l, w], y - 1., y + h);
    }
    for i in 0..s.steps(16, 12, 6) {
        let n = s.steps(16, 12, 6) as f32;
        let x = 18.6 + 10. * i as f32 / n;
        s.block(
            [226, 212, 184],
            [x, 5., 10. / n + 0.05, 10.],
            y - 1.,
            y + 0.7 + 8. * i as f32 / n,
        );
    }
    if !now {
        s.block(tone(mud, 12), [24.4, 5., 13.6, 14.6], y + 18.9, y + 19.8);
        for (i, (x, z, l, w, h)) in [
            (44., -24., 22., 24., 6.),
            (46., 20., 26., 22., 7.),
            (70., -2., 20., 30., 8.),
        ]
        .into_iter()
        .enumerate()
        {
            let g = LOW + 17.;
            s.block(tone(mud, 5 + 3 * i as i32), [x, z, l, w], g - 8., g + h);
            s.block(
                [226, 200, 160],
                [x, z, l - 1.4, w - 1.4],
                g + h - 0.3,
                g + h + 0.06,
            );
        }
    } else {
        for (x, z, l, w) in [(46., -22., 22., 20.), (48., 20., 24., 20.)] {
            rooms(s, tone(mud, 5), [x, z, l, w], LOW + 16.4, 1.8);
        }
    }
    // The library. It's tiny. All the books are on the floor now, in the right order.
    let p = Vec2::new(4.6, -20.);
    for (x, z, l, w) in [(0., -3., 8., 0.8), (-4., 0., 0.8, 6.)] {
        s.block(
            tone(mud, 12),
            [p.x + x, p.y + z, l, w],
            y - 0.5,
            y + if now { 2. } else { 4. },
        );
    }
    for shelf in 0..if now { 1 } else { 3 } {
        let h = y + 0.7 + 1. * shelf as f32;
        s.block(OAK, [p.x, p.y - 2.2, 7., 0.8], h - 0.1, h);
        for i in 0..s.steps(12, 6, 0) {
            let tint = tone(CLAY, (i as i32 * 7) % 19 - 9);
            s.block(
                tint,
                [p.x - 3.2 + 0.56 * i as f32, p.y - 2.2, 0.2, 0.6],
                h - 0.02,
                h + 0.56,
            );
        }
    }
    if now {
        bits(s, mud, 40, [-10., 10., 60., 50.], y);
        crowd(s, 5, [-10., 0., 30., 30.], y);
        for i in 0..14 {
            let p = Vec2::new(-80. + 24. * odd(i), -40. + 70. * odd(i + 30));
            beast(s, SHEEP, p, 6. * odd(i), y - 0.1);
        }
    } else {
        crowd(s, 34, [-16., 6., 44., 46.], y);
        for i in 0..6 {
            let p = Vec2::new(-40. + 7. * i as f32, 24. + 4. * odd(i));
            beast(
                s,
                Beast {
                    coat: [146, 126, 106],
                    size: [1.3, 1., 0.5],
                    horns: 0.,
                },
                p,
                6. * odd(i),
                y,
            );
            s.block([186, 92, 72], [p.x, p.y, 0.9, 0.9], y + 1., y + 1.6);
        }
        for i in 0..10 {
            let p = Vec2::new(-66. - 14. * (i / 5) as f32, -40. + 18. * (i % 5) as f32);
            s.block(
                tone(mud, (i * 5) % 13 - 6),
                [p.x, p.y, 12., 14.],
                y - 2.,
                y + 3.8,
            );
            s.light(
                SHADE,
                Vec3::new(p.x + 6.04, y, p.y),
                Vec2::X,
                [1.4, 2.2],
                false,
            );
        }
    }
    let p = Vec2::new(84., 30.);
    bush(s, p, high(p), 13.4, 1);
}
