//! Two trees. One of them's got a house in it.
use super::*;

/// A tall dark tree with its branches held close, as if somebody'd said it was cold.
fn spire(s: &mut Site, p: Vec2, lo: f32, h: f32, r: f32, i: usize) {
    let bark = [132, 86, 64];
    s.post(
        bark,
        p,
        &[
            (1.5 * r, lo - 0.4),
            (r, lo + 0.05 * h),
            (0.6 * r, lo + 0.6 * h),
            (0.14 * r, lo + 0.97 * h),
        ],
        s.steps(11, 8, 5),
    );
    for k in 0..s.steps(11, 8, 5) {
        let t = 0.46 + 0.5 * k as f32 / s.steps(11, 8, 5) as f32;
        let a = 2.4 * (k + i) as f32;
        let out = 0.09 * h * (1.2 - t);
        let c = tone([66, 98, 76], (24. * odd(k + 11 * i)) as i32 - 12);
        s.boulder(
            c,
            p + out * Vec2::from_angle(a),
            lo + t * h,
            0.12 * h * (1.3 - t),
        );
    }
    s.boulder([72, 106, 80], p, lo + 0.965 * h, 0.03 * h);
}

/// El Abuelo, the Grandfather, on Lake Menéndez. The lake's at `+z`.
pub(super) fn alerce(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let half = [190., 160.];
    let edge = |p: Vec2| 58. - p.y + 7. * (0.04 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        2. * ease(0., 12., d)
            + 16. * ease(60., 190., d)
            + 0.7 * (0.08 * p.x).sin() * ease(10., 30., d)
    };
    ground(s, half, [100, 84], high, |p, _, _| {
        let d = edge(p);
        if d < 0. {
            mix([92, 172, 162], [36, 92, 116], -0.03 * d)
        } else if d < 6. {
            [176, 170, 156]
        } else {
            mix(
                [86, 112, 58],
                [122, 116, 76],
                0.5 + 0.5 * (0.1 * p.x).sin() * (0.12 * p.y).cos(),
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let (h, r) = match phase {
        "seedling" => (1.2, 0.05),
        "young" => (30., 0.7),
        _ => (57., 1.4),
    };
    let path = [
        (22., 56., 1.),
        (26., 34., 1.),
        (10., 16., 1.),
        (-7., 9., 1.),
        (-14., -4., 1.),
        (-4., -13., 1.),
    ];
    let walk = phase == "walk";
    let inside = |p: Vec2| (p / Vec2::from(half)).length() < 0.76;
    let free =
        |p: Vec2| edge(p) > 9. && inside(p) && p.length() > 9. && (!walk || along(p, &path) > 2.);
    for i in 0..s.steps(70, 60, 60) {
        let p = Vec2::new(-144. + 288. * odd(i + 5), -122. + 190. * odd(i + 305));
        if free(p) {
            let k = 26. + 22. * odd(i + 605);
            spire(s, p, hi(p), k, 0.018 * k, i);
        }
    }
    jungle(s, half, 215, 15., false, hi, free);
    for i in 0..s.steps(120, 60, 0) {
        // Bamboo, and ferns like a hat with the top off.
        let p = Vec2::new(-60. + 120. * odd(i + 55), -50. + 100. * odd(i + 355));
        if free(p) {
            let c = [[112, 152, 72], [142, 162, 82]][i % 2];
            s.post(
                c,
                p,
                &[(0.15, hi(p) - 0.2), (0.2, hi(p) + 0.3), (1.1, hi(p) + 0.7)],
                7,
            );
        }
    }
    let g = hi(Vec2::ZERO);
    if phase == "seedling" {
        s.rod(
            [132, 86, 64],
            Vec3::new(0., g - 0.1, 0.),
            Vec3::new(0., g + h, 0.),
            r,
        );
        for k in 0..4 {
            s.boulder(
                [92, 142, 96],
                Vec2::ZERO,
                g + h * (0.4 + 0.2 * k as f32),
                0.16 - 0.03 * k as f32,
            );
        }
    } else {
        spire(s, Vec2::ZERO, g, h, r, 3);
    }
    if matches!(phase, "notch" | "walk") {
        // They cut a bit out to see, and it wasn't straight enough. So it got to stay.
        s.block([206, 146, 98], [0., r + 0.12, 0.9, 0.3], g + 1.4, g + 2.);
    }
    if phase == "notch" {
        folk(s, &[(-0.6, 3.6), (1.4, 3.8), (5., 5.)], g);
        for i in 0..5 {
            let z = 16. + 1.5 * (i % 3) as f32;
            let y = hi(Vec2::new(-16., z)) + 0.5 + 1. * (i / 3) as f32;
            s.beam(
                [172, 112, 78],
                Vec3::new(-24., y, z),
                Vec3::new(-9., y, z),
                0.6,
            );
        }
        launch(s, OAK, Vec2::new(16., 74.), 0.2, LOW, &[(0., 0.)]);
    }
    if walk {
        for w in path.windows(2) {
            let [a, b] = [0, 1].map(|k| Vec2::new(w[k].0, w[k].1));
            let y = hi(a).max(hi(b)) + 0.4;
            let v = b - a;
            s.placed(0.5 * (a + b), v.y.atan2(v.x), |s| {
                let l = v.length() + 1.2;
                s.block([172, 142, 108], [0., 0., l, 1.8], y - 1.4, y);
                for z in [-0.86, 0.86] {
                    s.block([152, 122, 92], [0., z, l, 0.1], y + 0.84, y + 0.96);
                }
            });
        }
        folk(
            s,
            &[(-6., 8.4), (-7.6, 8.8), (-11., 2.), (-6., -11.), (24., 44.)],
            hi(Vec2::new(-7., 8.)) + 0.4,
        );
        s.block([172, 142, 108], [22., 68., 3., 26.], LOW - 0.4, LOW + 0.9);
        s.placed(Vec2::new(34., 78.), 0.1, |s| {
            for z in [-2.4, 2.4] {
                s.taper(LIME, [0., z, 15., 1.4], LOW - 0.6, LOW + 1.3, [17., 1.8]);
            }
            s.block(LIME, [-0.6, 0., 13., 6.], LOW + 1.2, LOW + 3.8);
            s.block(PANE, [-0.6, 0., 13.1, 6.1], LOW + 2.2, LOW + 3.2);
        });
    }
}

/// The Casa del Árbol: a small house up a tree, a swing on it, and then nothing at all. The drop's at `+z`.
pub(super) fn swing(s: &mut Site) {
    let phase = s.phase.unwrap_or("swing");
    let half = [150., 130.];
    let high = |p: Vec2| {
        let d = 9. - p.y + 3. * (0.05 * p.x).sin();
        1. + 26. * ease(-34., 2., d) + 7. * ease(10., 100., d)
    };
    ground(s, half, [100, 86], high, |p, _, steep| {
        let k = (0.12 * p.x).sin() * (0.1 * p.y).cos();
        mix(
            mix([116, 158, 72], [142, 168, 82], 0.5 + 0.5 * k),
            [92, 122, 62],
            steep - 0.3,
        )
    });
    let hi = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 190, 9., false, hi, |p| {
        p.y < -34. || p.y > 46. || p.x.abs() > 60. && p.y < 4.
    });
    let g = hi(Vec2::ZERO);
    let bark = [122, 104, 86];
    s.post(
        bark,
        Vec2::ZERO,
        &[(0.7, g - 0.5), (0.45, g + 4.4), (0.2, g + 7.6)],
        8,
    );
    for (a, l) in [(0.3f32, 3.4), (2.2, 3.), (3.6, 3.6), (5.2, 3.)] {
        let v = l * Vec2::from_angle(a);
        s.beam(bark, Vec3::new(0., g + 5.4, 0.), point(v, g + 8.), 0.16);
        s.boulder([92, 126, 70], v, g + 8.4, 1.7);
    }
    s.boulder([98, 134, 74], Vec2::ZERO, g + 9.2, 2.);
    let cow = |s: &mut Site, x: f32, z: f32, t: f32| {
        let p = Vec2::new(x, z);
        beast(s, [226, 220, 210], p, t, hi(p), [1.8, 0.7, 0.8], 0.7);
        if s.near() {
            s.placed(p, t, |s| {
                s.block(
                    [52, 48, 46],
                    [-0.2, 0., 0.7, 0.72],
                    hi(p) + 0.9,
                    hi(p) + 1.3,
                )
            });
        }
    };
    if phase == "cows" {
        for (x, z, t) in [
            (-20., -8., 0.4),
            (-26., -14., 2.),
            (18., -16., 3.4),
            (24., -9., 1.),
        ] {
            cow(s, x, z, t);
        }
    }
    if phase == "swing" {
        let y = g + 3.2;
        let wood = [172, 126, 82];
        s.block(wood, [0., -0.6, 4.6, 4.2], y - 0.2, y);
        s.block([152, 106, 70], [0., -0.8, 3.2, 3.], y, y + 2.1);
        s.ridged([112, 82, 60], [0., -0.8, 4., 3.8], y + 2.05, 1.3);
        pane(s, PANE, Vec3::new(0., y + 0.8, 0.7), Vec2::Y, [1.1, 0.8]);
        for z in [-2.6, 1.4] {
            s.block(wood, [0., z, 4.6, 0.08], y + 0.8, y + 0.9);
        }
        for i in 0..9 {
            let t = i as f32 / 9.;
            s.block(
                wood,
                [-2.6 - 2.6 * (1. - t), -1., 0.5, 1.1],
                g + 3.2 * t - 0.1,
                g + 3.2 * t + 0.1,
            );
        }
        // He's got a telescope, and a radio. He's telling everybody what it's doing.
        folk(s, &[(1.4, 1.)], y);
        s.rod(
            SOOT,
            Vec3::new(1.6, y + 1.2, 1.4),
            Vec3::new(2., y + 1.5, 2.4),
            0.07,
        );
        let y = g + 5.6;
        s.beam(
            [152, 116, 82],
            Vec3::new(3.4, y, -1.),
            Vec3::new(3.4, y, 5.),
            0.14,
        );
        s.beam(
            [152, 116, 82],
            Vec3::new(3.4, g - 0.4, 2.4),
            Vec3::new(3.4, y, 2.4),
            0.14,
        );
        // They're right out over the edge, and they've let go with one hand to wave.
        let seat = Vec3::new(3.4, y - 2.6, 9.6);
        for x in [-0.4, 0.4] {
            s.rod(SOOT, Vec3::new(3.4 + x, y, 4.8), seat + x * Vec3::X, 0.04);
        }
        s.block([172, 126, 82], [3.4, 9.6, 0.9, 0.36], seat.y - 0.08, seat.y);
        folk(s, &[(3.4, 9.6)], seat.y - 0.5);
        folk(
            s,
            &[(5., -4.), (6., -5.), (7., -6.), (8., -7.), (9.2, -8.)],
            hi(Vec2::new(7., -6.)),
        );
        cottage(
            s,
            [[206, 172, 126], [142, 92, 66]],
            [-30., -22., 10., 6.],
            hi(Vec2::new(-30., -22.)) + 0.3,
            2.7,
        );
        for (x, z) in [(30., -4.), (34., -4.)] {
            s.block(
                [206, 72, 62],
                [x, z, 0.24, 0.24],
                hi(Vec2::new(32., -4.)) - 0.4,
                hi(Vec2::new(32., -4.)) + 4.4,
            );
        }
        s.block(
            [206, 72, 62],
            [32., -4., 4.4, 0.24],
            hi(Vec2::new(32., -4.)) + 4.3,
            hi(Vec2::new(32., -4.)) + 4.5,
        );
    }
}
