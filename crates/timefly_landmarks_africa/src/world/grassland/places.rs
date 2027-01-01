//! A grave, a very long walk, and some people who came to look at ants.
use super::beasts::*;
use super::*;

/// Beho Beho. One stone, some trees, and the elephants still come by. `+x` is east.
pub(super) fn grave(s: &mut Site) {
    let phase = s.phase.unwrap_or("stone");
    ground(
        s,
        [90., 76.],
        [44, 38],
        |p| 1.2 * (0.05 * p.x).sin() * (0.06 * p.y).cos(),
        |p, _, _| tone(grass(p), -4),
    );
    for i in 0..s.steps(40, 22, 10) {
        let a = Vec2::from_angle(TAU * odd(i + 1)) * Vec2::new(72., 60.);
        let p = a * (0.3 + 0.7 * odd(i + 41));
        if p.y > 0. && p.x.abs() < 24. {
            continue;
        }
        if i.is_multiple_of(3) {
            acacia(s, p, LOW, 6. + 4. * odd(i + 81));
        } else {
            s.tree(p, LOW, 4. + 4. * odd(i + 81));
        }
    }
    // One good tree to be under.
    s.post(OAK, Vec2::new(-5., -4.), &[(0.7, 0.2), (0.5, 6.6)], 7);
    for (x, z) in [(-1.6, -1.8), (-7.4, -2.6), (-4.4, -6.6), (-4.8, -0.6)] {
        s.beam(OAK, Vec3::new(-5., 3.2, -4.), Vec3::new(x, 6.8, z), 0.2);
    }
    s.boulder([112, 134, 78], Vec2::new(-4.6, -3.6), 8., 4.8);
    for (x, z, k) in [(-34., 26., 1.), (-41., 31., 0.8), (-38., 36., 0.45)] {
        elephant(s, Vec2::new(x, z), 0.2, LOW, k);
    }
    if phase == "stone" {
        for (l, w, y) in [(3.2, 1.9, 0.9), (2.7, 1.4, 1.2)] {
            s.block([192, 186, 172], [0., 0., l, w], 0.3, LOW + y - 0.4);
        }
        s.block([132, 98, 62], [0., 0., 0.9, 0.6], LOW + 0.7, LOW + 0.86);
        for i in 0..s.steps(18, 12, 0) {
            let a = Vec2::from_angle(TAU * i as f32 / 18.);
            s.boulder(LIME, a * Vec2::new(3.4, 2.6), LOW + 0.04, 0.24);
        }
    }
    // He liked butterflies. They've no idea, but they come.
    if s.near() {
        for i in 0..9 {
            let c = [[232, 182, 72], [236, 232, 222], [112, 152, 206]][i % 3];
            let p = Vec2::new(-4. + 9. * odd(i + 3), -3. + 6. * odd(i + 33));
            let y = LOW + 1.2 + 1.4 * odd(i + 63);
            for z in [-1., 1.] {
                s.beam(
                    c,
                    Vec3::new(p.x, y, p.y),
                    Vec3::new(p.x, y + 0.12, p.y + 0.16 * z),
                    0.05,
                );
            }
        }
    }
}

/// The plains of Badingilo, when everybody's going the same way. They go along `+x`.
pub(super) fn migration(s: &mut Site) {
    let phase = s.phase.unwrap_or("counted");
    let pool = |p: Vec2| ((p - Vec2::new(30., 52.)) / Vec2::new(46., 11.)).length() < 1.;
    ground(
        s,
        [210., 120.],
        [90, 52],
        |_| 0.,
        |p, _, _| {
            if pool(p) {
                WATER
            } else if (p.y - 2. - 9. * (0.03 * p.x).sin()).abs() < 17. {
                // Six million sets of feet.
                [178, 146, 104]
            } else {
                [150, 158, 88]
            }
        },
    );
    for i in 0..s.steps(260, 120, 0) {
        let x = -160. + 320. * odd(i);
        let wide = 20. - 40. * odd(i + 300);
        let p = Vec2::new(x, 2. + 9. * (0.03 * x).sin() + wide);
        let b = if i.is_multiple_of(3) { KOB_BLACK } else { KOB };
        beast(s, b, p, 0.3 * odd(i + 600) - 0.15, LOW);
    }
    for i in 0..s.steps(16, 9, 4) {
        let p = Vec2::new(-150. + 300. * odd(i + 11), -58. - 26. * odd(i + 41));
        acacia(s, p, LOW, 5. + 4. * odd(i + 71));
    }
    let tusks = match phase {
        "many" => 18,
        "few" => 0,
        _ => 3,
    };
    for i in 0..tusks {
        let p = Vec2::new(-90. + 11. * i as f32, 74. - 8. * odd(i + 2));
        elephant(s, p, 0.1 * odd(i), LOW, 0.5 + 0.5 * odd(i + 22));
    }
    if phase == "counted" {
        for (i, x) in [-40., -34., -28.].into_iter().enumerate() {
            tent(s, [122, 132, 96], Vec2::new(x, -40. - 2. * i as f32), LOW);
        }
        folk(s, &[(-32., -34.), (-29., -33.), (-22., -36.)], LOW);
        s.rod(
            [112, 112, 112],
            Vec3::new(-20., 0.4, -42.),
            Vec3::new(-20., 9., -42.),
            0.09,
        );
    }
}

/// The research station by the Comoé river. `+x` is east.
pub(super) fn station(s: &mut Site) {
    let phase = s.phase.unwrap_or("open");
    ground(
        s,
        [130., 110.],
        [60, 52],
        |_| 0.,
        |p, _, _| {
            if phase == "open" && (p.x.abs() < 3. || p.y.abs() < 2.4) && p.length() < 72. {
                [192, 142, 102]
            } else {
                tone(grass(p), -14)
            }
        },
    );
    let clear = if phase == "quiet" { 8. } else { 66. };
    for i in 0..s.steps(120, 60, 20) {
        let a = Vec2::from_angle(TAU * odd(i + 2)) * Vec2::new(104., 88.);
        let p = a * odd(i + 132).sqrt();
        if p.length() > clear {
            s.tree(p, LOW, 5. + 5. * odd(i + 262));
        }
    }
    // Termite towers, which were here first and have air conditioning.
    for i in 0..7 {
        let p = Vec2::from_angle(0.9 * i as f32 + 0.4) * (52. + 9. * odd(i));
        s.post(
            [178, 112, 78],
            p,
            &[
                (1.5, 0.3),
                (1.1, 1.6),
                (0.5, 3. + odd(i + 9)),
                (0., 3.8 + odd(i + 9)),
            ],
            7,
        );
    }
    match phase {
        "camp" => {
            for i in 0..7 {
                let p = Vec2::from_angle(0.9 * i as f32) * 15.;
                tent(s, [112, 132, 102], p, LOW);
            }
            s.block(OAK, [0., 0., 4., 1.4], LOW + 0.7, LOW + 0.85);
            s.ridged(THATCH, [0., 0., 8., 6.], 3., 1.8);
            for (x, z) in [(-3.6, -2.6), (3.6, -2.6), (3.6, 2.6), (-3.6, 2.6)] {
                s.block(OAK, [x, z, 0.2, 0.2], 0.3, 3.2);
            }
            folk(s, &[(3., 5.), (-6., 4.), (1., -5.)], LOW);
        }
        "open" => {
            // The laboratory, with the sun on its roof doing the work.
            s.block(LIME, [-22., -18., 36., 21.], 0.3, 4.2);
            s.ridged([172, 92, 70], [-22., -18., 39., 24.], 4., 4.6);
            for i in 0..s.steps(12, 6, 3) {
                let x = 14. + 6.2 * (i % 4) as f32;
                let z = -34. + 6. * (i / 4) as f32;
                s.block([52, 68, 104], [x, z, 5.2, 3.6], 1.5, 1.65);
                s.block([142, 142, 142], [x, z, 0.3, 0.3], 0.3, 1.6);
            }
            for i in 0..14 {
                let [x, z] = [-44. + 14. * (i % 7) as f32, 16. + 15. * (i / 7) as f32];
                s.block([222, 202, 168], [x, z, 6.4, 5.4], 0.3, 3.2);
                s.hipped([172, 92, 70], [x, z, 8.2, 7.2], [3., 5.4]);
            }
            s.post(
                [146, 146, 146],
                Vec2::new(10., -6.),
                &[(1.2, 0.3), (0.8, 11.)],
                8,
            );
            s.post(
                LIME,
                Vec2::new(10., -6.),
                &[(0.8, 10.6), (2.4, 11.8), (2.4, 14.2), (0., 15.)],
                10,
            );
            folk(s, &[(-10., 2.), (-7., 3.), (4., 9.), (20., 24.)], LOW);
            // Somebody small on the edge of the trees is watching them watch.
            for (x, z) in [(66., -8.), (68., -6.5)] {
                s.boulder([54, 48, 46], Vec2::new(x, z), LOW + 0.4, 0.5);
            }
        }
        _ => {
            for (x, z, t) in [(-3., 4., 0.4), (4., 7., 1.2), (0., 12., 2.)] {
                beast(s, KOB, Vec2::new(x, z), t, LOW);
            }
        }
    }
}
