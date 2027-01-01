//! Up, up, and up with a lid on.
use super::*;

/// The Crestones, on Chirripó: a row of stone fingers, counting something.
pub(super) fn crestones(s: &mut Site) {
    let phase = s.phase.unwrap_or("hut");
    let half = [230., 190.];
    let ridge = |p: Vec2| p.y + 16. * (0.02 * p.x).sin();
    let high = |p: Vec2| {
        let r = ridge(p).abs();
        2. + 52. * ease(150., 8., r) * ease(230., 90., p.x.abs()) + 3. * wobble(p, 0.06, 0.05)
            - 2. * ease(60., 100., p.x) * ease(40., 80., p.y)
    };
    let burnt = phase == "fire";
    ground(s, half, [126, 104], high, |p, _, steep| {
        let grass = mix(
            [172, 160, 96],
            [132, 142, 82],
            0.5 + 0.5 * wobble(p, 0.05, 0.07),
        );
        let c = if burnt {
            mix(grass, [72, 64, 58], 0.9 + 0.7 * wobble(p, 0.03, 0.04))
        } else {
            grass
        };
        mix(c, [142, 134, 126], 1.6 * steep - 1.1)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // They go up in slabs, with cracks to put your feet in, if you're a lizard.
    for (i, (x, k, wide)) in [
        (-62., 14., 5.),
        (-50., 26., 6.),
        (-39., 38., 7.),
        (-27., 31., 6.),
        (-17., 52., 8.),
        (-3., 60., 9.),
        (10., 43., 7.),
        (21., 49., 7.),
        (33., 28., 6.),
        (43., 34., 6.),
        (55., 17., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, -16. * (0.02 * x).sin() + 5. * odd(i + 5) - 2.5);
        let y = high(p);
        let lean = 3. * odd(i + 25) - 1.5;
        for (j, (t, w)) in [(0., 1.), (0.34, 0.86), (0.66, 0.6)]
            .into_iter()
            .enumerate()
        {
            let c = tone([158, 148, 138], (22. * odd(3 * i + j + 45)) as i32 - 11);
            let q = [p.x + lean * t, p.y, 1.5 * w * wide, w * wide];
            let up = [0.42, 0.74, 1.][j];
            s.taper(
                c,
                q,
                y - 4. + t * k,
                y + up * k,
                [0.9 * w * wide, 0.5 * w * wide],
            );
        }
    }
    for i in 0..s.steps(260, 150, 50) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 611) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.82 || ridge(p).abs() < 14. {
            continue;
        }
        // Nothing up here grows higher than a knee. It's the wind's idea.
        let c = if burnt {
            [58, 52, 48]
        } else {
            tone([102, 122, 66], (20. * odd(i + 1211)) as i32 - 10)
        };
        s.boulder(c, p, lo(p) + 0.2, 0.7 + 0.9 * odd(i + 1811));
    }
    let camp = Vec2::new(-20., 74.);
    let y = lo(camp);
    match phase {
        "priest" => {
            folk(s, &[(camp.x, camp.y), (camp.x + 2., camp.y + 1.)], y);
            let p = camp + Vec2::new(5., 2.);
            folk(s, &[(p.x, p.y)], lo(p));
            tent(
                s,
                [222, 212, 186],
                [camp.x - 6., camp.y + 2.],
                lo(camp - 6. * Vec2::X),
            );
        }
        "hut" => {
            // A long low one, for forty people to lie in and say how cold it is.
            for x in [-11., 11.] {
                let p = camp + Vec2::new(x, 6.);
                let y = lo(p) + 0.6;
                s.block([142, 134, 126], [p.x, p.y, 21., 9.4], y - 4., y);
                s.block([206, 196, 172], [p.x, p.y, 19.6, 8.], y, y + 2.8);
                s.ridged([112, 126, 122], [p.x, p.y, 21., 9.6], y + 2.7, 2.2);
                for k in 0..5 {
                    let at = Vec3::new(p.x - 7.6 + 3.8 * k as f32, y + 1., p.y + 4.);
                    pane(s, PANE, at, Vec2::Y, [1.6, 1.1]);
                }
            }
            for (x, z) in [(-22., 58.), (-18., 57.), (8., 44.), (10., 42.)] {
                let p = Vec2::new(x, z);
                folk(s, &[(x, z)], lo(p));
            }
        }
        _ => {}
    }
}

/// The Boiling Lake, on Dominica. Somebody's left it on.
pub(super) fn kettle(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [150., 130.];
    let mid = Vec2::new(0., -6.);
    let rim = |p: Vec2| {
        let v = p - mid;
        let a = v.y.atan2(v.x);
        v.length() * (1. + 0.09 * (2. * a + 0.5).sin() + 0.05 * (5. * a).sin())
    };
    let low = phase == "fountain";
    let level = if low { 2.4 } else { 12. };
    // There's a gap at `+z`, where it dribbles.
    let gap = |p: Vec2| ease(16., 7., (p.x - 3. * (0.08 * p.y).sin()).abs()) * ease(0., 26., p.y);
    let high = |p: Vec2| {
        let r = rim(p);
        let wall =
            20. * ease(27., 46., r) + 26. * ease(46., 116., r) * (1. - 0.8 * ease(-10., 70., p.y));
        let cut = (level + wall + 1.6 * wobble(p, 0.13, 0.11) * ease(34., 50., r)).max(1.);
        cut - (cut - level + 2.6 * ease(30., 110., p.y)).max(0.) * gap(p)
    };
    ground(s, half, [122, 106], high, |p, _, steep| {
        let r = rim(p);
        if r < if low { 5. } else { 30. } {
            return mix([204, 210, 206], [156, 168, 166], 0.05 * r);
        }
        let clay = mix(
            [206, 196, 172],
            [186, 142, 96],
            0.5 + 0.6 * wobble(p, 0.16, 0.13),
        );
        let green = tone([92, 122, 62], (16. * wobble(p, 0.1, 0.12)) as i32);
        let c = mix(clay, [226, 212, 122], 1.4 * wobble(p, 0.07, 0.09) - 0.6);
        mix(c, green, ease(54., 82., r) - 0.25 * steep)
    });
    // The middle's always coming up to see who it is.
    let bumps: &[(f32, f32, f32)] = if low {
        &[(0., 0., 1.6)]
    } else {
        &[
            (0., 0., 3.4),
            (4., 3., 2.6),
            (-4., 2., 2.8),
            (1., -5., 2.4),
            (-2., 6., 2.),
            (6., -3., 1.8),
        ]
    };
    for &(x, z, k) in bumps {
        let p = mid + Vec2::new(x, z);
        s.post(
            [212, 218, 214],
            p,
            &[
                (1.5 * k, level + 0.2),
                (1.1 * k, level + 0.3 + 0.22 * k),
                (0.3 * k, level + 0.3 + 0.4 * k),
            ],
            10,
        );
    }
    if low {
        // It ran out, and it was cross about it.
        for i in 0..7 {
            let a = 0.9 * i as f32;
            let top = mid + 1.6 * Vec2::from_angle(a);
            s.rod(
                [216, 222, 220],
                point(mid, level),
                point(top, level + 5. + 2. * odd(i + 5)),
                0.24,
            );
        }
    }
    // Steam. You can see it's round, and then you can't see anything.
    for i in 0..s.steps(26, 18, 10) {
        let a = 2.4 * i as f32;
        let up = 3. + 1.3 * i as f32;
        let p = mid
            + (1.6 + 0.3 * i as f32 * if low { 0.5 } else { 1. }) * Vec2::from_angle(a)
            + 0.5 * up * Vec2::new(-0.7, 0.1);
        s.boulder([232, 234, 232], p, level + up, 2. + 0.12 * i as f32);
    }
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 420, 7., false, lo, |p| {
        rim(p) > 74. && gap(p) < 0.2
    });
    let party = |s: &mut Site, n: usize| {
        for i in 0..n {
            let p = Vec2::new(-46. - 2.2 * (i % 3) as f32, 14. + 2. * i as f32);
            folk(s, &[(p.x, p.y)], lo(p));
        }
    };
    match phase {
        "found" | "fountain" => party(s, 3),
        "park" => party(s, 7),
        _ => {}
    }
}

/// Nanny Town, in the Blue Mountains, over the Stony River. If you can see it, they've seen you.
pub(super) fn nanny(s: &mut Site) {
    let phase = s.phase.unwrap_or("kept");
    let half = [240., 210.];
    let river = [
        (-240., 120., 6.),
        (-90., 96., 7.),
        (30., 124., 6.),
        (240., 92., 7.),
    ];
    let top = |p: Vec2| (p - Vec2::new(0., -26.)) / Vec2::new(76., 38.);
    let high = |p: Vec2| {
        let r = top(p).length();
        let brook = along(p, &river);
        let bank = ease(-1., 40., brook);
        let back = 58. * ease(-60., -190., p.y) * ease(230., 60., p.x.abs());
        1. + bank * (6. + 74. * ease(2.3, 0.86, r) + back * ease(0.9, 1.8, r))
            + 4. * bank * wobble(p, 0.05, 0.06) * ease(1., 1.5, r)
    };
    let homes = phase == "town";
    ground(s, half, [128, 112], high, |p, _, steep| {
        if along(p, &river) < 0. {
            return mix([122, 142, 126], [212, 222, 216], wobble(p, 0.3, 0.4) - 0.3);
        }
        let c = tone(FLOOR, (14. * wobble(p, 0.07, 0.06)) as i32);
        let c = mix(c, [132, 116, 92], 0.8 * steep - 1.);
        if homes {
            mix(c, [166, 142, 106], 1.5 - 1.5 * top(p).length())
        } else {
            c
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 700, 15., false, lo, |p| {
        along(p, &river) > 5. && (!homes || top(p).length() > 0.9)
    });
    for i in 0..s.steps(36, 24, 10) {
        let x = -200. + 11.4 * i as f32;
        let p = Vec2::new(x, 0.);
        let z = (60..150)
            .map(|z| z as f32)
            .min_by(|a, b| {
                let d = |z: f32| along(Vec2::new(p.x, z), &river);
                d(*a).total_cmp(&d(*b))
            })
            .unwrap_or(100.);
        let q = Vec2::new(x, z + 12. * odd(i + 5) - 6.);
        s.boulder(
            tone([142, 138, 132], (i % 5) as i32 * 4),
            q,
            1.4,
            1. + 1.6 * odd(i + 55),
        );
    }
    match phase {
        "town" => {
            for i in 0..s.steps(18, 18, 14) {
                let a = 2.4 * i as f32;
                let v = 0.76 * (i as f32 / 18.).sqrt();
                let p = Vec2::new(0., -26.) + v * Vec2::new(70., 34.) * Vec2::from_angle(a);
                hut(s, [p.x, p.y, 6.4, 4.8], lo(p), 2.2);
            }
            // A man with a cow's horn. If soldiers come he blows it, and it says how many, and what with.
            let p = Vec2::new(16., 12.);
            folk(s, &[(16., 12.), (18., 11.)], lo(p));
            s.rod(
                [226, 212, 182],
                Vec3::new(16.2, lo(p) + 1.5, 12.2),
                Vec3::new(16.9, lo(p) + 1.9, 13.),
                0.1,
            );
            // And a tree with no branches on, to look from.
            let q = Vec2::new(13., 8.);
            s.rod(OAK, point(q, lo(q)), point(q, 97.9), 0.16);
            for (x, z) in [
                (-20., -22.),
                (-17., -20.),
                (4., -14.),
                (30., -30.),
                (0., -40.),
            ] {
                folk(s, &[(x, z)], lo(Vec2::new(x, z)));
            }
            for i in 0..24 {
                // Yams. You go up the pole, and then you've been a good yam.
                let p = Vec2::new(36. + 2.4 * (i % 6) as f32, -16. - 2.4 * (i / 6) as f32);
                if s.near() {
                    s.rod(OAK, point(p, lo(p)), point(p, lo(p) + 2.), 0.05);
                    s.boulder([112, 146, 72], p, lo(p) + 0.9, 0.5);
                }
            }
        }
        "kept" => {
            let p = Vec2::new(4., -22.);
            folk(s, &[(4., -22.), (6., -21.), (8., -22.)], lo(p));
            for i in 0..5 {
                let q = Vec2::new(-10. + 5. * i as f32, -30.);
                s.boulder([146, 142, 134], q, lo(q), 0.7);
            }
        }
        "left" => {
            for i in 0..5 {
                let q = Vec2::new(-20. + 10. * i as f32, -26. - 3. * (i % 2) as f32);
                s.block(
                    [146, 142, 134],
                    [q.x, q.y, 4., 0.6],
                    lo(q) - 0.4,
                    lo(q) + 0.6,
                );
            }
        }
        _ => {}
    }
}
