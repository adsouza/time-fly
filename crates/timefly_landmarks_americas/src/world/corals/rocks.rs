//! Rocks a long way from anywhere. One of them's new, and one of them's broken.
use super::*;

/// How much of San Benedicto there's room for: half.
const HALF: f32 = 0.5;
const ASH: Colour = [150, 138, 126];
const LAVA: Colour = [62, 56, 54];

/// San Benedicto, which was an ordinary island until breakfast on the first of August 1952.
pub(super) fn barcena(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    let before = phase == "quiet";
    let old: &[(f32, f32, f32)] = &[
        (-420., 560., 230.),
        (0., 120., 520.),
        (520., -800., 430.),
        (560., -1300., 330.),
    ];
    let high = |p: Vec2| {
        let q = p / HALF;
        let d = along(q, old);
        let mut y = if d < 0. {
            40. * ease(0., -50., d) + 66. * ease(-80., -420., d)
        } else {
            -90. * ease(0., 150., d)
        };
        // Herrera's crater, at the old end.
        let r = q.distance(Vec2::new(560., -900.));
        y += 70. * ease(330., 210., r) - 74. * ease(190., 60., r);
        if !before {
            let r = q.length();
            let a = q.to_angle();
            let rib = (26. * a).sin() * ease(420., 760., r) * ease(1180., 900., r);
            let cone = 300. - 236. * ((r - 400.) / 640.).clamp(0., 1.) - 14. * rib;
            let edge = 1050. + 60. * (5. * a).sin();
            let cone = cone * ease(edge + 40., edge - 20., r) - 90. * ease(edge, edge + 150., r);
            let inside = 170. * ease(400., 180., r) - 46. * ease(150., 60., r);
            y = y.max(cone - inside);
            // It got as far as the sea, and there was a lot of steam and then there wasn't.
            let d = along(q, &[(720., 420., 90.), (1000., 640., 260.)]);
            y = y.max(26. * ease(20., -60., d) - 90. * ease(0., 150., d));
        }
        HALF * y
    };
    isle(s, [760., 830.], [150, 164], high, |p, y, steep| {
        let q = p / HALF;
        let lava = along(q, &[(720., 420., 90.), (1000., 640., 260.)]) < 0.;
        if y < 0.5 {
            [86, 112, 120]
        } else if before {
            if steep > 0.5 {
                [132, 112, 94]
            } else {
                tone(
                    [142, 150, 94],
                    (10. * (0.04 * p.x + 0.03 * p.y).sin()) as i32,
                )
            }
        } else if lava || q.length() < 150. {
            tone(LAVA, (8. * (0.09 * p.x).sin()) as i32)
        } else if phase == "listed" && y < 26. && q.length() > 800. {
            [152, 148, 112]
        } else {
            tone(ASH, (12. * (26. * q.to_angle()).sin()) as i32)
        }
    });
    match phase {
        "quiet" => {
            // Rock wrens. There isn't another sort like them, and in a minute there won't be this one.
            for i in 0..40 {
                let p = Vec2::new(-60. + 160. * odd(i + 5), -40. + 160. * odd(i + 55));
                bird(s, [132, 112, 92], p, TAU * odd(i + 95), high(p) - 0.1, 0.5);
            }
        }
        "cone" => {
            for i in 0..7 {
                let k = i as f32;
                let p = Vec2::new(500. + 10. * k, 330. - 7. * k);
                s.boulder(tone([226, 228, 228], -4 * i), p, 18. + 9. * k, 8. + 2.4 * k);
            }
        }
        _ => {
            dive_boat(s, Vec2::new(-596., 130.), 1.2, 0.);
            for i in 0..5 {
                let p = Vec2::new(-574. + 5. * odd(i), 100. + 13. * i as f32);
                folk(s, &[(p.x, p.y)], -1.1);
            }
        }
    }
    for i in 0..14 {
        let at = Vec3::new(
            -560. + 60. * odd(i + 2),
            20. + 20. * odd(i + 22),
            60. + 90. * odd(i + 42),
        );
        glider(s, FEATHER, at, TAU * odd(i + 62), 1.7);
    }
}

/// Where the arch's stone is at `x`: its bottom, its top, and half how thick.
fn span(x: f32) -> [f32; 3] {
    let top = 43. - 0.012 * (x + 4.) * (x + 4.) - 1.2 * (0.5 * x).sin();
    let hole = (x + 1.) / 14.;
    let low = if hole.abs() < 1. {
        27. * (1. - hole.powi(4)).sqrt() - 6.
    } else {
        -30.
    };
    [low, top, 7.5 + 1.6 * (0.31 * x).sin() + 0.06 * x.abs()]
}

/// Darwin's Arch. It isn't Darwin's; he never came this way. `+x` is east.
pub(super) fn arch(s: &mut Site) {
    let phase = s.phase.unwrap_or("fallen");
    let rock: Colour = [138, 112, 92];
    // The flat bit it stands on, just about under water.
    isle(
        s,
        [90., 60.],
        [36, 24],
        |p| {
            let d = (p / Vec2::new(58., 34.)).length();
            1.1 * ease(1., 0.8, d) - 34. * ease(1., 1.46, d)
        },
        |_, y, _| {
            if y > 0.4 {
                [112, 98, 86]
            } else {
                [96, 128, 132]
            }
        },
    );
    let n = s.steps(70, 40, 24);
    let at = |i: usize| -35. + 70. * i as f32 / n as f32;
    let gone = phase == "fallen";
    for i in 0..n {
        let [a, b] = [at(i), at(i + 1)];
        let mid = 0.5 * (a + b);
        // The middle of the lid fell in, at twenty past eleven, with a boatful of people watching.
        if gone && (-14. ..12.).contains(&mid) {
            continue;
        }
        let [p, q] = [span(a), span(b)];
        let c = tone(rock, (12. * (0.9 * mid).sin()) as i32);
        for (k, (lo, hi)) in [(0., 0.3), (0.3, 0.62), (0.62, 1.)].into_iter().enumerate() {
            let c = tone(c, 9 * (k as i32) - 9);
            let y = |u: [f32; 3], t: f32| u[0] + t * (u[1] - u[0]);
            // Undercut at the bottom, where the sea's been at it.
            let w = |u: [f32; 3], t: f32| u[2] * (0.8 + 0.34 * t - 0.22 * t * t);
            for z in [-1., 1.] {
                let quad = [
                    Vec3::new(a, y(p, lo), z * w(p, lo)),
                    Vec3::new(b, y(q, lo), z * w(q, lo)),
                    Vec3::new(b, y(q, hi), z * w(q, hi)),
                    Vec3::new(a, y(p, hi), z * w(p, hi)),
                ];
                face(s.m.part(c), &quad, z * Vec3::Z);
            }
            let ends = [
                (
                    i == 0 || gone && a > 11. && a - 70. / (n as f32) < 12.,
                    a,
                    p,
                    Vec3::NEG_X,
                ),
                (
                    i + 1 == n || gone && b < -13. && b + 70. / (n as f32) > -14.,
                    b,
                    q,
                    Vec3::X,
                ),
            ];
            for (_, x, u, out) in ends.into_iter().filter(|e| e.0) {
                let quad = [
                    Vec3::new(x, y(u, lo), -w(u, lo)),
                    Vec3::new(x, y(u, lo), w(u, lo)),
                    Vec3::new(x, y(u, hi), w(u, hi)),
                    Vec3::new(x, y(u, hi), -w(u, hi)),
                ];
                face(s.m.part(c), &quad, out);
            }
        }
        for (t, up) in [(1., Vec3::Y), (0., Vec3::NEG_Y)] {
            let y = |u: [f32; 3]| u[0] + t * (u[1] - u[0]);
            let w = |u: [f32; 3]| u[2] * (0.8 + 0.12 * t);
            let quad = [
                Vec3::new(a, y(p), -w(p)),
                Vec3::new(b, y(q), -w(q)),
                Vec3::new(b, y(q), w(q)),
                Vec3::new(a, y(p), w(p)),
            ];
            let c = if t > 0.5 {
                [206, 198, 182]
            } else {
                tone(rock, -20)
            };
            face(s.m.part(c), &quad, up);
        }
    }
    if gone {
        for i in 0..14 {
            let p = Vec2::new(-11. + 21. * odd(i + 3), -11. + 22. * odd(i + 33));
            let r = 1.4 + 2.4 * odd(i + 63);
            s.boulder(tone(rock, (20. * odd(i)) as i32 - 10), p, 0.3 * r, r);
        }
    }
    for i in 0..18 {
        let x = -33. + 66. * odd(i + 70);
        if !(gone && (-15. ..13.).contains(&x)) {
            bird(
                s,
                FEATHER,
                Vec2::new(x, 4. * odd(i + 90) - 2.),
                TAU * odd(i),
                span(x)[1] - 0.1,
                1.,
            );
        }
    }
    for i in 0..10 {
        let at = Vec3::new(
            -50. + 100. * odd(i + 7),
            30. + 26. * odd(i + 27),
            60. * odd(i + 47) - 30.,
        );
        glider(s, SOOT, at, TAU * odd(i + 57), 2.3);
    }
    if phase != "arch" {
        dive_boat(s, Vec2::new(-20., 82.), 0.2, 0.);
        launch(
            s,
            SOOT,
            Vec2::new(16., 52.),
            2.,
            0.,
            &[(-1., 0.), (0.4, 0.3), (1.4, -0.3)],
        );
        for i in 0..4 {
            folk(s, &[(22. + 2. * i as f32, 46. + odd(i))], -1.2);
        }
    }
}

/// Malpelo, which is a mountain top with no mountain and no top. The long way's south-west to north-east.
const SPINE: [(f32, f32, f32); 5] = [
    (-560., 470., 130.),
    (-330., 260., 250.),
    (0., 0., 300.),
    (300., -260., 230.),
    (520., -460., 120.),
];

pub(super) fn malpelo(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    let high = |p: Vec2| {
        let d = along(p, &SPINE);
        if d > 0. {
            return -34. * ease(0., 40., d);
        }
        let out = (-d / 220.).min(1.);
        let rib = (0.045 * (p.x + p.y)).sin() * (0.021 * (p.x - p.y) + 1.).sin();
        let shelf = p.distance(TERRACE);
        let y = 300. * (1. - (1. - out) * (1. - out)) + 28. * rib * (4. * out * (1. - out));
        let y = y.max(24. * ease(0., -14., d));
        y + (92. - y) * ease(62., 34., shelf)
    };
    isle(s, [760., 660.], [152, 132], high, |p, y, steep| {
        let k = (9. * (0.05 * (p.x + p.y)).sin()) as i32;
        if y < 0.5 && steep < 0.6 {
            [72, 102, 116]
        } else if steep > 0.9 {
            tone([112, 98, 90], k)
        } else if steep > 0.3 {
            tone([138, 122, 110], k)
        } else {
            // Lichen, and what boobies do.
            tone([176, 166, 148], k)
        }
    });
    // The Three Musketeers, who are rocks. There's four of them if you count properly.
    for (i, (x, z, h, r)) in [
        (668., -560., 46., 26.),
        (620., -604., 34., 20.),
        (704., -604., 28., 17.),
        (-660., 566., 40., 24.),
    ]
    .into_iter()
    .enumerate()
    {
        s.post(
            tone([122, 106, 96], 6 * i as i32 - 9),
            Vec2::new(x, z),
            &[
                (1.5 * r, -30.),
                (r, 2.),
                (0.7 * r, 0.7 * h),
                (0.2 * r, h),
                (0., h + 0.6),
            ],
            8,
        );
    }
    let n = if phase == "quiet" { 330 } else { 280 };
    for i in 0..s.steps(n, n / 3, 0) {
        let r = 62. * odd(i + 8).sqrt();
        let p = TERRACE + Vec2::from_angle(TAU * odd(i + 508)) * r;
        let camp = phase != "quiet" && (p - TERRACE).length() < 24.;
        if !camp {
            bird(s, FEATHER, p, TAU * odd(i + 1008), high(p) - 0.1, 1.);
        }
    }
    for i in 0..22 {
        let at = Vec3::new(
            TERRACE.x + 160. * odd(i + 4) - 40.,
            100. + 50. * odd(i + 54),
            TERRACE.y - 120. + 200. * odd(i + 84),
        );
        glider(s, FEATHER, at, TAU * odd(i + 104), 1.7);
    }
    if phase != "quiet" {
        post(s, high(TERRACE));
        // The front door. You jump off the boat and catch the bottom of it.
        let a = TERRACE + Vec2::new(26., 30.);
        let y = high(a).max(20.);
        let out = Vec2::new(58., 58.);
        let [root, tip] = [a, a + out].map(|p| Vec3::new(p.x, y + 1., p.y));
        s.beam([206, 172, 62], root, tip + 4. * Vec3::Y, 0.5);
        for z in [-0.5, 0.5] {
            s.rod(
                LIME,
                tip + Vec3::new(z, 4., -z),
                tip + Vec3::new(z, -y - 0.4, -z),
                0.1,
            );
        }
        for i in 0..12 {
            let c = tip + (4. - (y + 4.) * i as f32 / 12.) * Vec3::Y;
            s.rod(
                LIME,
                c + Vec3::new(-0.5, 0., 0.5),
                c + Vec3::new(0.5, 0., -0.5),
                0.08,
            );
        }
        launch(
            s,
            [82, 92, 84],
            Vec2::new(tip.x + 3., tip.z),
            0.8,
            0.,
            &[(-1., 0.), (1., 0.)],
        );
        dive_boat(s, Vec2::new(330., 190.), 0.8, 0.);
    }
}

/// The only flat place there is.
const TERRACE: Vec2 = Vec2::new(165., 190.);

/// A few soldiers, a flag, and a great many crabs.
fn post(s: &mut Site, g: f32) {
    let t = TERRACE;
    for (x, z, l) in [(-10., -6., 12.), (7., -8., 9.), (10., 8., 8.)] {
        cottage(
            s,
            [[206, 212, 200], [112, 128, 104]],
            [t.x + x, t.y + z, l, 6.],
            g,
            2.8,
        );
    }
    s.block(LIME, [t.x - 4., t.y + 12., 0.2, 0.2], g - 0.4, g + 9.);
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        Vec3::new(t.x - 4., g + 8.6, t.y + 12.),
        3.0,
        2.4,
        0.12,
        timefly_landmarks_kit::flags::Pattern::HorizontalStripes(vec![
            ([236, 196, 62], 2),
            ([62, 92, 162], 1),
            ([196, 52, 58], 1),
        ]),
    ));
    folk(
        s,
        &[
            (t.x - 2., t.y + 14.),
            (t.x + 1., t.y + 13.),
            (t.x + 14., t.y),
        ],
        g,
    );
    for i in 0..30 {
        let p = t + Vec2::new(-20. + 40. * odd(i + 2), -18. + 38. * odd(i + 42));
        if s.near() {
            s.block([152, 82, 62], [p.x, p.y, 0.22, 0.16], g - 0.1, g + 0.12);
        }
    }
}
