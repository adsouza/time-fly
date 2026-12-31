//! Taputapuātea, on Ra'iātea: a floor of black stones and a wall of coral slabs. `-x` is the lagoon, and `+x`,
//! where the slabs stand, is the end you don't go to.
use super::*;

pub(super) fn court(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    // A piece of the point it stands on, since the map's so coarse that it's sea here.
    let land = |k: f32| -> Vec<Vec2> {
        shore([70., 48.], k)
            .iter()
            .map(|p| *p - Vec2::X * 6.)
            .collect()
    };
    s.polygon(SAND, &land(1.), -34., 0.02);
    s.polygon(TURF, &land(0.93), -0.2, 0.3);
    s.block([120, 116, 108], [0., 0., 62., 46.], 0., LOW);
    let n = s.steps(150, 60, 24);
    for i in 0..n {
        let p = Vec2::new(-28. + 52. * odd(i), -21. + 42. * odd(i + 71));
        let c = tone(BASALT, 26 * (i as i32 % 3) - 10);
        s.block(
            c,
            [p.x, p.y, 1.8 + odd(i + 5), 1.5 + odd(i + 8)],
            LOW - 0.1,
            LOW + 0.08 + 0.08 * odd(i + 2),
        );
    }
    let small = phase == "first";
    let ahu = if small {
        [18., 4.6, 1.5]
    } else {
        [40., 7.4, 2.7]
    };
    platform(s, ahu, phase == "left");
    match phase {
        "first" => {
            standing(s, 3, 1.6);
            folk(s, &[(4., -3.), (3., 1.), (5., 4.), (-20., 3.)], LOW);
            boats(s, 1);
        }
        "gathering" => {
            standing(s, 7, 2.4);
            // Tall boards for the gods to sit on, and houses for the drums.
            for z in [-17., -9., 0., 9., 17.] {
                s.block([164, 120, 78], [19.4, z, 0.3, 0.9], LOW, 5.);
                s.block([206, 92, 60], [19.4, z, 0.36, 0.5], 3., 4.7);
                s.block([164, 120, 78], [19.4, z, 0.34, 1.8], 4.9, 5.4);
            }
            hut(s, [-8., -29., 13., 6.], 0.1, 2.6);
            hut(s, [10., -30., 9., 6.], 0.1, 2.6);
            boats(s, 4);
            folk(
                s,
                &[
                    (-24., 2.),
                    (-23., 5.),
                    (-22., -3.),
                    (-10., 4.),
                    (-9., 1.),
                    (-8., -6.),
                    (2., 0.),
                    (3., 8.),
                    (4., -9.),
                    (11., 1.),
                    (-12., 12.),
                    (-16., -13.),
                ],
                LOW,
            );
        }
        "left" => {
            for i in 0..18 {
                let p = Vec2::new(-28. + 56. * odd(i + 3), -21. + 42. * odd(i + 50));
                s.boulder(LEAF, p, 0.4, 0.8 + 1.2 * odd(i));
            }
            for (x, z) in [(-20., 14.), (6., -15.), (12., 17.), (-6., 18.)] {
                s.tree(Vec2::new(x, z), 0.3, 11.);
            }
        }
        _ => {
            standing(s, 6, 2.2);
            for (x, z) in [
                (-34., 18.),
                (-34., -20.),
                (-20., -27.),
                (4., -28.),
                (20., 28.),
                (-10., 28.),
            ] {
                palm(s, Vec2::new(x, z), 0., 11.);
            }
            folk(s, &[(-35., 2.), (-36., 4.), (-35., -3.)], 0.3);
        }
    }
}

/// The `ahu`: coral slabs on their edges with a filling of stones. `[long, wide, high]`.
fn platform(s: &mut Site, [l, w, h]: [f32; 3], fallen: bool) {
    let x = 26.;
    s.block(
        [112, 108, 104],
        [x, 0., w - 0.8, l - 0.8],
        0.,
        LOW + 0.72 * h,
    );
    let n = (l / 2.1) as usize;
    for i in 0..n {
        let z = l * ((i as f32 + 0.5) / n as f32 - 0.5);
        for side in [-1., 1.] {
            if fallen && (i * 5 + (side > 0.) as usize).is_multiple_of(4) {
                s.block(
                    CORAL,
                    [x + side * (0.5 * w + 1.5), z, 2.4, 1.9],
                    0.3,
                    LOW + 0.3,
                );
                continue;
            }
            let high = h * (0.82 + 0.3 * odd(i + if side > 0. { 30 } else { 0 }));
            s.taper(
                tone(CORAL, -12 * (i as i32 % 3)),
                [x + side * 0.5 * w, z, 0.55, l / n as f32 - 0.12],
                0.,
                LOW + high,
                [0.4, 0.8 * l / n as f32],
            );
        }
    }
    for side in [-1., 1.] {
        for q in [-0.25, 0.25] {
            s.block(
                CORAL,
                [x + q * w, side * 0.5 * l, 0.46 * w, 0.5],
                0.,
                LOW + 0.9 * h,
            );
        }
    }
    for i in 0..s.steps(16, 9, 5) {
        s.boulder(
            tone(BASALT, 20),
            Vec2::new(
                x + (w - 2.4) * (odd(i) - 0.5),
                (l - 3.) * (odd(i + 17) - 0.5),
            ),
            LOW + 0.66 * h,
            0.5,
        );
    }
}

/// Stones to lean your back on, for the people who were allowed to sit down.
fn standing(s: &mut Site, n: usize, h: f32) {
    for i in 0..n {
        let z = 32. * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.taper(
            BASALT,
            [16. - 2. * odd(i), z, 0.5, 1.],
            0.,
            LOW + h * (0.7 + 0.3 * odd(i + 4)),
            [0.3, 0.6],
        );
    }
}

/// Canoes with two hulls each, from a long way off.
fn boats(s: &mut Site, n: usize) {
    for i in 0..n {
        s.placed(
            Vec2::new(-42., -22. + 14. * i as f32),
            0.12 * i as f32,
            |s| {
                for z in [-1.7, 1.7] {
                    s.placed(Vec2::new(0., z), 0., |s| canoe(s, 15., 0.1, false));
                }
                s.block([188, 152, 106], [0., 0., 7., 4.4], 0.76, 0.96);
                s.ridged(THATCH, [-0.8, 0., 3., 2.6], 1.7, 0.8);
                s.beam(OAK, Vec3::new(1.6, 0.9, 0.), Vec3::new(1.6, 9., 0.), 0.22);
                let part = s.m.part([206, 176, 120]);
                let sail = [
                    Vec3::new(1.7, 1.4, 0.),
                    Vec3::new(1.7, 8.8, 0.),
                    Vec3::new(5.4, 8., 0.4),
                    Vec3::new(4.2, 3.6, 0.3),
                ];
                face(part, &sail, Vec3::Z);
                let back: Vec<Vec3> = sail.into_iter().rev().collect();
                face(part, &back, Vec3::NEG_Z);
            },
        );
    }
}
