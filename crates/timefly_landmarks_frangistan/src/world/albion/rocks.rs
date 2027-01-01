//! A castle on a plug, a dish on a railway, and a ring of stones that nobody left a note about.
use super::*;

/// Edinburgh: a volcano that stopped, with a castle on it. It goes off at one o'clock.
pub(super) fn edinburgh(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [150., 110.];
    // +x is down the hill, towards the town.
    let edge = |p: Vec2| {
        let q = p / Vec2::new(98., 62.);
        1. - q.length() - 0.05 * (5. * q.y.atan2(q.x)).sin() - 0.03 * (11. * q.y.atan2(q.x)).sin()
    };
    let tail = |p: Vec2| ease(30., 6., p.y.abs()) * ease(40., 76., p.x);
    let high = |p: Vec2| {
        let rock = 38. * ease(-0.12, 0.13, edge(p))
            + 10. * ease(0.2, 0.5, edge(p))
            + 1.4 * wobble(p, 0.13, 0.12) * ease(-0.2, 0., edge(p)) * ease(0.2, 0., edge(p));
        let street = 34. * tail(p) * ease(170., 90., p.x).max(0.72);
        1.4 + rock.max(street)
    };
    s.land(
        half.into(),
        [s.steps(120, 74, 40), s.steps(90, 56, 30)],
        high,
        |p, steep| {
            if p.length() > 1.4 * half[0] {
                return None;
            }
            let c = mix(
                [98, 128, 72],
                [126, 142, 82],
                0.5 + 0.6 * wobble(p, 0.07, 0.06),
            );
            let c = mix(
                c,
                tone(ROCK, (18. * wobble(p, 0.4, 0.3)) as i32),
                1.7 * steep - 0.4,
            );
            let flat = edge(p) > 0.16 || tail(p) > 0.9 && p.x > 80.;
            Some(if flat { [162, 154, 140] } else { c })
        },
    );
    let y = |x: f32, z: f32| high(Vec2::new(x, z)) + 0.02;
    let stone: Colour = [152, 138, 118];
    let bit = |s: &mut Site, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32| {
        let lo = y(x, z) - 1.5;
        let hi = y(x, z) + eaves;
        s.block(stone, [x, z, l, w], lo, hi);
        glaze(
            s,
            None,
            [x, z, l, w],
            &[hi - 3.4, hi - 7.2][..if eaves > 8. { 2 } else { 1 }],
            [1.1, 2., 4.],
        );
        if rise > 0. {
            let turn = if l > w { 0. } else { 0.5 * PI };
            s.placed(Vec2::new(x, z), turn, |s| {
                s.ridged(SLATE, [0., 0., l.max(w) + 0.4, l.min(w) + 0.6], hi, rise)
            });
        }
    };
    let wall = |s: &mut Site, pts: &[(f32, f32)], up: f32| {
        for w in pts.windows(2) {
            let [a, b] = [w[0], w[1]].map(Vec2::from);
            let n = s.steps(4, 2, 1);
            for i in 0..n {
                let [p, q] = [i, i + 1].map(|k| a.lerp(b, k as f32 / n as f32));
                let lo = high(p).min(high(q)) - 5.;
                let hi = high(p).max(high(q)) + up;
                s.walling(stone, [p, q], 1.8, [lo, hi]);
                if s.near() {
                    s.merlons(stone, [p, q], hi, 2.4, [1.3, 0.9, 0.7]);
                }
            }
        }
    };
    let ring = [
        (74., 30.),
        (30., 46.),
        (-20., 48.),
        (-66., 32.),
        (-82., 0.),
        (-64., -36.),
        (-14., -48.),
        (36., -44.),
        (74., -26.),
    ];
    if phase == "huts" {
        // A fort of logs, and everybody in it called themselves the Gododdin, and mostly had dinner.
        for i in 0..9 {
            let v = Vec2::from_angle(0.7 * i as f32) * Vec2::new(44., 26.) * (0.5 + 0.5 * odd(i));
            let lo = high(v);
            s.post(
                [146, 122, 92],
                v,
                &[(4., lo - 1.), (4., lo + 1.8)],
                s.steps(12, 9, 6),
            );
            s.post(
                [172, 146, 92],
                v,
                &[(5., lo + 1.6), (0., lo + 5.6)],
                s.steps(12, 9, 6),
            );
        }
        for w in ring.windows(2) {
            let [a, b] = [w[0], w[1]].map(Vec2::from);
            s.walling(
                OAK,
                [a, b],
                0.8,
                [high(a).min(high(b)) - 4., high(a).max(high(b)) + 3.],
            );
        }
        folk(
            s,
            &[(10., 0.), (12., 2.), (-8., 6.)],
            high(Vec2::new(8., 2.)),
        );
        return;
    }
    wall(s, &ring, 1.6);
    // The chapel. It's the oldest thing up here, and every time they've knocked everything down they've gone round it.
    bit(s, [-2., -20., 10., 5.6], 4., 2.6);
    let old = phase == "david";
    if old {
        let lo = y(52., 8.) - 4.;
        s.block(stone, [52., 8., 17., 15.], lo, lo + 34.);
        for v in SIDES {
            let q = Vec2::new(52., 8.) + v * if v.x != 0. { 8.2 } else { 7.2 };
            s.merlons(
                stone,
                [q - 7. * v.perp(), q + 7. * v.perp()],
                lo + 34.,
                2.4,
                [1.3, 1.3, 0.7],
            );
        }
        bit(s, [20., 26., 30., 11.], 7., 5.);
        bit(s, [-34., 10., 24., 9.], 6., 4.);
        folk(s, &[(20., 6.), (22., 7.), (4., 4.)], y(18., 6.));
        return;
    }
    // The Half Moon Battery's got what's left of David's Tower inside it, like a stone in a plum.
    let p = Vec2::new(64., 6.);
    s.post(
        stone,
        p,
        &[(19., high(p) - 24.), (17., high(p) + 6.)],
        s.steps(24, 16, 10),
    );
    for i in 0..7 {
        let v = Vec2::from_angle(-1.2 + 0.4 * i as f32);
        let q = p + 15. * v;
        s.beam(
            DARK,
            point(q - 1.4 * v, high(p) + 6.8),
            point(q + 2.4 * v, high(p) + 7.),
            0.22,
        );
    }
    bit(s, [38., 22., 40., 12.], 13., 5.);
    let q = Vec2::new(44., 14.);
    s.post(stone, q, &[(2.6, high(q)), (2.6, high(q) + 19.)], 8);
    s.post(
        LEAD,
        q,
        &[
            (3., high(q) + 19.),
            (1.4, high(q) + 21.),
            (0., high(q) + 23.),
        ],
        8,
    );
    bit(s, [8., 34., 32., 12.], 9., 6.);
    if phase == "now" || phase == "barracks" {
        // Six hundred soldiers lived in this. From outside it looks as if they'd ordered it for somewhere flatter.
        bit(s, [-52., 6., 15., 52.], 17., 4.);
        bit(s, [-8., 12., 13., 38.], 10., 5.);
        bit(s, [12., -34., 30., 10.], 8., 4.);
        // Down at the front: a door with a moat, that's never had any water in.
        let g = Vec2::new(98., 0.);
        s.block(stone, [98., 0., 12., 17.], high(g) - 3., high(g) + 11.);
        s.light(
            DARK,
            Vec3::new(104.02, high(g), 0.),
            Vec2::X,
            [4., 5.4],
            false,
        );
        s.merlons(
            stone,
            [Vec2::new(104., -8.5), Vec2::new(104., 8.5)],
            high(g) + 11.,
            2.2,
            [1.2, 1.2, 0.8],
        );
    }
    if phase == "now" {
        // The gun's for telling the ships what time it is. They've got phones. It does it anyway.
        let g = Vec2::new(16., -42.);
        s.beam(
            [72, 86, 72],
            point(g, y(16., -42.) + 2.2),
            point(g + Vec2::new(0., -5.), y(16., -42.) + 3.2),
            0.24,
        );
        s.block(
            [72, 86, 72],
            [g.x, g.y, 2., 2.4],
            y(16., -42.) + 0.2,
            y(16., -42.) + 1.8,
        );
        s.post(
            [238, 238, 232],
            g + Vec2::new(0., -7.6),
            &[
                (0.2, y(16., -42.) + 3.),
                (1.6, y(16., -42.) + 3.8),
                (0., y(16., -42.) + 5.6),
            ],
            8,
        );
        folk(
            s,
            &[
                (12., -38.),
                (13.4, -37.),
                (19., -38.),
                (21., -37.),
                (10., -36.),
            ],
            y(14., -38.),
        );
        let f = Vec2::new(64., 6.);
        s.rod(
            [236, 236, 230],
            point(f, high(f) + 6.),
            point(f, high(f) + 19.),
            0.14,
        );
        s.block(
            [44, 82, 152],
            [f.x - 2.2, f.y, 4., 0.08],
            high(f) + 16.2,
            high(f) + 18.8,
        );
        s.block(
            [240, 240, 240],
            [f.x - 2.2, f.y, 4., 0.12],
            high(f) + 17.3,
            high(f) + 17.7,
        );
        folk(
            s,
            &[(120., 4.), (122., 3.), (124., -6.), (128., 6.), (118., -4.)],
            y(122., 0.),
        );
    } else {
        folk(
            s,
            &[(10., 4.), (12., 5.), (-24., 0.), (-26., 2.), (-28., 1.)],
            y(0., 4.),
        );
    }
}

/// The Lovell Telescope at Jodrell Bank: an ear the size of a village. It lives on a railway that only goes round.
pub(super) fn lovell(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let steel: Colour = [222, 224, 222];
    let grey: Colour = [142, 148, 152];
    if phase != "carts" {
        s.ring([176, 172, 162], Vec2::ZERO, [48., 58.], 0., 0.62);
        s.ring([112, 98, 86], Vec2::ZERO, [53., 54.4], 0., 0.8);
    }
    if phase == "carts" {
        // It started with some carts left over from the war, in a field that belonged to the plants people.
        for (i, (x, z)) in [(-14., 6.), (2., 12.), (16., 0.)].into_iter().enumerate() {
            s.block([92, 102, 72], [x, z, 6., 2.6], 1.2, 3.6);
            for dx in [-2., 2.] {
                s.block(DARK, [x + dx, z, 1., 2.9], 0.5, 1.4);
            }
            if i == 1 {
                s.rod(grey, Vec3::new(x, 3.6, z), Vec3::new(x, 9., z), 0.1);
                for k in 0..4 {
                    let y = 5. + 1.1 * k as f32;
                    s.rod(
                        grey,
                        Vec3::new(x - 1.6, y, z),
                        Vec3::new(x + 1.6, y, z),
                        0.05,
                    );
                }
            }
        }
        folk(s, &[(4., 15.), (6., 16.), (-10., 10.)], 0.62);
        return;
    }
    // Two towers, that used to belong to battleships: the parts that turned the guns round.
    let axle = 50.5;
    for side in [-1., 1.] {
        let x = 47. * side;
        for (a, b) in [(-14., -3.), (14., 3.)] {
            for dx in [-4., 4.] {
                s.beam(
                    grey,
                    Vec3::new(x + dx, 2., a),
                    Vec3::new(x + 0.4 * dx, axle, b),
                    0.55,
                );
            }
            for k in 0..s.steps(7, 4, 0) {
                let [t, u] = [k, k + 1].map(|v| v as f32 / s.steps(7, 4, 1) as f32);
                let at = |t: f32, d: f32| {
                    Vec3::new(
                        x + d * (4. - 2.4 * t),
                        2. + (axle - 2.) * t,
                        a + (b - a) * t,
                    )
                };
                s.rod(grey, at(t, -1.), at(u, 1.), 0.18);
            }
        }
        for k in 0..s.steps(6, 3, 1) {
            let t = (k as f32 + 1.) / 7.;
            let z = 14. - 11. * t;
            s.rod(
                grey,
                Vec3::new(x, 2. + 48. * t, -z),
                Vec3::new(x, 2. + 48. * t, z),
                0.22,
            );
        }
        s.block(steel, [x, 0., 8., 9.], axle - 4., axle + 4.);
        s.block(grey, [x, 0., 9., 32.], 1.3, 3.);
        for z in [-14., -9., 9., 14.] {
            s.block(DARK, [x, z, 2.4, 3.2], 0.7, 1.5);
        }
    }
    s.block(grey, [0., 0., 86., 5.], 1.6, 3.6);
    // The dish, 76 metres over the top. If you fell in, you'd roll about for a while.
    let tilt = match phase {
        "sputnik" => 0.95,
        _ => 0.5,
    };
    let (sin, cos) = f32::sin_cos(tilt);
    let turn = |v: Vec3| {
        // Lean it towards +z about the axle.
        Vec3::new(v.x, axle + v.y * cos - v.z * sin, v.y * sin + v.z * cos)
    };
    let bowl = |r: f32, a: f32, off: f32| {
        turn(Vec3::new(r * a.cos(), r * r / 91.6 - 9. + off, r * a.sin()))
    };
    let [rows, cols] = [s.steps(8, 5, 3), s.steps(36, 24, 14)];
    s.shell(steel, rows, cols, |u, v| bowl(38.1 * u, TAU * v, 0.));
    s.shell(grey, rows, cols, |u, v| bowl(38.1 * u, -TAU * v, -0.35));
    // Its bones, on the back.
    let deep = |r: f32| -13. + 11. * (r / 38.1);
    for k in 0..s.steps(16, 12, 6) {
        let a = TAU * k as f32 / s.steps(16, 12, 6) as f32;
        let at = |r: f32| turn(Vec3::new(r * a.cos(), deep(r) - 4., r * a.sin()));
        s.beam(grey, at(6.), at(37.), 0.3);
        if s.near() {
            for r in [14., 22., 30., 37.] {
                s.rod(grey, at(r), bowl(r, a, -0.3), 0.18);
            }
        }
    }
    for r in [20., 34.] {
        let n = s.steps(24, 14, 8);
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|v| TAU * v as f32 / n as f32);
            let at = |a: f32| turn(Vec3::new(r * a.cos(), deep(r) - 4., r * a.sin()));
            s.rod(grey, at(a), at(b), 0.2);
        }
    }
    let tip = turn(Vec3::new(0., 14., 0.));
    s.beam(steel, turn(Vec3::new(0., -9., 0.)), tip, 0.7);
    s.beam(steel, tip, turn(Vec3::new(0., 16.4, 0.)), 1.1);
    if phase != "sputnik" {
        // A wheel underneath each side, from when they made it stronger, and it got heavier, so they made it stronger.
        for x in [-14., 14.] {
            let n = s.steps(18, 10, 6);
            for k in 0..n {
                let [a, b] = [k, k + 1].map(|v| PI + PI * v as f32 / n as f32);
                let at = |a: f32| Vec3::new(x, axle + 38. * a.sin(), 38. * a.cos());
                s.beam(steel, at(a), at(b), 0.6);
            }
        }
    }
    s.block([176, 122, 92], [0., 78., 30., 11.], 0., 5.);
    s.block([112, 112, 114], [0., 78., 31., 12.], 4.8, 5.4);
    glaze(s, None, [0., 78., 30., 11.], &[1.6], [2.4, 2., 3.6]);
    let y = 0.64;
    if phase == "now" {
        // Falcons live in the tower, so the pigeons don't. It isn't written down anywhere, but it's their job.
        for (x, z, h) in [(-30., 12., 70.), (22., -18., 84.)] {
            for side in [-1., 1.] {
                s.beam(
                    DARK,
                    Vec3::new(x, h, z),
                    Vec3::new(x + 1.4 * side, h + 0.5, z - 0.4),
                    0.1,
                );
            }
        }
        folk(
            s,
            &[
                (4., 68.),
                (6., 69.),
                (-6., 67.),
                (-8., 68.4),
                (18., 66.),
                (-20., 66.),
            ],
            y,
        );
    } else {
        folk(s, &[(4., 68.), (6., 69.), (-6., 67.)], y);
    }
    for i in 0..18 {
        let v = Vec2::from_angle(TAU * i as f32 / 18.);
        if v.y < 0.7 {
            tree(s, v * (74. + 6. * odd(i)), 9. + 5. * odd(i + 4), i);
        }
    }
}

/// The Ring of Brodgar, in Orkney. Sixty stones standing in a circle as if they'd just stopped talking.
pub(super) fn brodgar(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [96., 96.];
    let high = |p: Vec2| {
        let r = p.length();
        let bridge = ease(5., 2.5, (p.x + p.y).abs() * 0.707);
        let ditch = ease(54.5, 58., r) * ease(66., 62., r) * (1. - bridge);
        let deep = if phase == "new" || phase == "digging" {
            2.6
        } else {
            1.4
        };
        3.2 + 0.7 * wobble(p, 0.03, 0.04) - deep * ditch
    };
    s.land(
        half.into(),
        [s.steps(96, 60, 30), s.steps(96, 60, 30)],
        high,
        |p, _| {
            if p.length() > 95. {
                return None;
            }
            let r = p.length();
            let raw = (56. ..64.).contains(&r) && (phase == "new" || phase == "digging");
            if raw {
                return Some([142, 126, 104]);
            }
            let heather = ease(
                0.,
                0.5,
                0.6 * wobble(p, 0.09, 0.08)
                    + 0.5 * wobble(Vec2::new(p.x + 0.7 * p.y, p.y - 0.6 * p.x), 0.13, 0.11),
            ) * ease(53., 50., r);
            let grass = mix(
                [112, 142, 72],
                [142, 152, 82],
                0.5 + 0.6 * wobble(p, 0.05, 0.06),
            );
            Some(mix(
                grass,
                [142, 92, 112],
                if phase == "digging" || phase == "new" {
                    0.
                } else {
                    heather
                },
            ))
        },
    );
    let lo = |p: Vec2| high(p);
    for i in 0..60 {
        let a = TAU * i as f32 / 60. + 0.05;
        let p = 51.8 * Vec2::from_angle(a);
        let h = 2.2 + 2.3 * odd(i + 3);
        let now = (i * 7) % 60 < 36;
        let up = match phase {
            "digging" => i < 34,
            "new" => true,
            _ => now,
        };
        let c = tone([152, 146, 132], (22. * odd(i + 90)) as i32 - 11);
        let y = lo(p);
        if up {
            // Thin, like toast, with the top cut on a slant. The hills here break that way.
            s.placed(p, facing_in(a), |s| {
                let w = 0.9 + 0.6 * odd(i + 30);
                s.taper(c, [0., 0., w, 0.36], y - 0.8, y + h - 0.6, [0.9 * w, 0.3]);
                s.taper(
                    c,
                    [-0.12 * w, 0., 0.66 * w, 0.3],
                    y + h - 0.62,
                    y + h,
                    [0.2, 0.24],
                );
            });
        } else if phase != "digging" && i % 3 == 0 {
            s.block(tone(c, -12), [p.x, p.y, 1.4, 1.1], y - 0.4, y + 0.6);
        }
    }
    match phase {
        "digging" => {
            // They've got antlers for shovels. It's solid rock.
            for i in 0..12 {
                let v = Vec2::from_angle(3.4 + 0.12 * i as f32) * 60.;
                folk(s, &[(v.x, v.y)], lo(v));
            }
            let a = TAU * 35. / 60.;
            let p = 48. * Vec2::from_angle(a);
            let y = lo(p);
            s.beam(
                [152, 146, 132],
                point(p, y + 0.5),
                point(p + 3. * Vec2::from_angle(a), y + 1.8),
                0.4,
            );
            for k in 0..8 {
                let q = p - Vec2::from_angle(a) * (4. + 1.3 * k as f32);
                folk(s, &[(q.x, q.y + 0.5 * (k % 2) as f32)], lo(q));
            }
        }
        "new" => {
            let who: Vec<_> = (0..30)
                .map(|i| {
                    let v = 40. * Vec2::from_angle(0.21 * i as f32);
                    (v.x, v.y)
                })
                .collect();
            folk(s, &who, lo(Vec2::new(30., 20.)));
        }
        _ => {
            for i in 0..12 {
                sheep(
                    s,
                    Vec2::new(-80. + 34. * odd(i), 34. + 40. * odd(i + 40)),
                    i,
                );
            }
            let q = Vec2::new(60., 24.);
            folk(
                s,
                &[(q.x, q.y), (q.x + 1.6, q.y + 1.), (q.x + 9., q.y - 4.)],
                lo(q),
            );
        }
    }
}

fn facing_in(a: f32) -> f32 {
    0.5 * PI - a
}
