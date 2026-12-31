//! L'Anse aux Meadows. Turf houses, by people who'd come by accident and were wondering whether to stay.
//! `-x` is the sea.
use super::*;

const SOD: Colour = [98, 124, 66];
const EARTH: Colour = [112, 92, 70];
const BOG: Colour = [128, 132, 82];

pub(super) fn halls(s: &mut Site) {
    let phase = s.phase.unwrap_or("replicas");
    s.block(BOG, [-46., 0., 24., 100.], 0., 0.62);
    brook(s);
    match phase {
        "halls" => {
            for (x, z, l) in [(0., -34., 24.), (4., 2., 22.), (-2., 38., 29.)] {
                hall(s, Vec2::new(x, z), l, true);
            }
            for (x, z) in [(14., -30.), (16., 8.), (14., 40.), (12., 22.)] {
                hall(s, Vec2::new(x, z), 6., z < 30.);
            }
            forge(s, true);
            for (z, on) in [(-18., true), (18., false)] {
                s.placed(Vec2::new(-46., z), 0.12 * z, |s| ship(s, on));
            }
            folk(
                s,
                &[
                    (-20., -30.),
                    (-21., -28.),
                    (-18., 4.),
                    (-30., 16.),
                    (-31., 18.),
                    (-14., 36.),
                ],
                0.,
            );
        }
        "humps" => {
            for (x, z, l) in [(0., -34., 24.), (4., 2., 22.), (-2., 38., 29.)] {
                dent(s, Vec2::new(x, z), l);
            }
            for (x, z) in [(14., -30.), (16., 8.), (14., 40.), (12., 22.)] {
                dent(s, Vec2::new(x, z), 6.);
            }
        }
        _ => {
            // The real ones have been covered up again. These are next door, where you're allowed in.
            hall(s, Vec2::new(0., -4.), 28., true);
            hall(s, Vec2::new(16., 16.), 8., false);
            hall(s, Vec2::new(14., -26.), 7., false);
            for i in 0..12 {
                let a = PI * i as f32 / 6.;
                s.rod(
                    [150, 128, 98],
                    Vec3::new(4. + 26. * a.cos(), 0., -2. + 34. * a.sin()),
                    Vec3::new(4. + 26. * a.cos(), 1.6, -2. + 34. * a.sin()),
                    0.08,
                );
            }
            s.block([166, 146, 116], [-26., 26., 3., 40.], 0., 0.66);
            s.placed(Vec2::new(-46., -20.), 0.2, |s| ship(s, false));
            folk(
                s,
                &[
                    (-14., -6.),
                    (-13., -4.),
                    (-26., 14.),
                    (-26., 20.),
                    (-12., 10.),
                ],
                0.67,
            );
        }
    }
}

/// The little brook where the iron was. You get it out of the mud with your hands.
fn brook(s: &mut Site) {
    let line: Vec<[Vec2; 2]> = (0..11)
        .map(|i| {
            let x = -44. + 10. * i as f32;
            let mid = Vec2::new(x, 56. + 2.6 * (0.6 * i as f32).sin());
            [mid - Vec2::Y * 1.4, mid + Vec2::Y * 1.4]
        })
        .collect();
    for w in line.windows(2) {
        s.polygon(SEA, &[w[0][0], w[1][0], w[1][1], w[0][1]], 0., 0.64);
    }
}

/// A house of sods with bowed sides. The roof's grass and you could keep a goat on it.
fn hall(s: &mut Site, p: Vec2, long: f32, fire: bool) {
    let half = 0.5 * long;
    let wide = if long > 12. { 4. } else { 2.7 };
    let tall = if long > 12. { 4.6 } else { 3.2 };
    s.placed(p, 0.5 * PI, |s| {
        let bow = |t: f32| 1. - 0.24 * t * t;
        let n = s.steps(12, 8, 4);
        s.with_finish(Finish::Matte, |s| {
            s.shell(SOD, n, 8, |u, v| {
                let t = 2. * u - 1.;
                let w = wide * bow(t);
                let q = 2. * v - 1.;
                let ridge = tall * (0.92 + 0.08 * (1. - t * t));
                let y = if q.abs() > 0.8 {
                    1.5 * (1. - (q.abs() - 0.8) / 0.2)
                } else {
                    1.5 + (ridge - 1.5) * (1. - q.abs() / 0.8)
                };
                Vec3::new(t * half, y, -q * w)
            });
        });
        for side in [-1., 1.] {
            let w = wide * bow(1.);
            let x = side * half;
            let ring = [
                Vec3::new(x, 0., -w),
                Vec3::new(x, 0., w),
                Vec3::new(x, 1.5, 0.8 * w),
                Vec3::new(x, 0.92 * tall, 0.),
                Vec3::new(x, 1.5, -0.8 * w),
            ];
            face(s.m.part(EARTH), &ring, Vec3::X * side);
        }
        s.block(SOD, [0., 0., long - 1., 1.4 * wide], 0., 1.4);
        // The door's a frame of wood in the side.
        for x in if long > 12. {
            vec![-0.24 * long, 0.2 * long]
        } else {
            vec![0.]
        } {
            let z = wide * bow(x / half) - 0.1;
            s.block(OAK, [x, z, 1.7, 0.9], 0., 2.3);
            pane(s, DARK, Vec3::new(x, 0.1, z + 0.46), Vec2::Y, [1.1, 1.8]);
        }
        if fire {
            s.block(OAK, [1., 0., 1., 1.], tall - 0.3, tall + 0.24);
        }
    });
    if fire {
        smoke(s, Vec3::new(p.x, tall + 0.7, p.y + 1.), 1.);
    }
}

/// What a turf house looks like after a while. Someone who lived here thought they were Indian mounds.
fn dent(s: &mut Site, p: Vec2, long: f32) {
    let wide = if long > 12. { 7. } else { 4.6 };
    for (x, z, l, w) in [
        (0., -0.5 * long, wide + 1.6, 1.8),
        (0., 0.5 * long, wide + 1.6, 1.8),
        (-0.5 * wide, 0., 1.8, long),
        (0.5 * wide, 0., 1.8, long),
    ] {
        s.taper(SOD, [p.x + x, p.y + z, l, w], 0., 0.72, [l - 1., w - 1.]);
    }
}

/// Where they made the nails: about a hundred, and nearly all of them for mending the boat.
fn forge(s: &mut Site, lit: bool) {
    let p = Vec2::new(-22., 66.);
    s.block(EARTH, [p.x, p.y, 5., 4.], 0., 1.9);
    s.ridged(SOD, [p.x, p.y, 5.8, 5.], 1.8, 1.4);
    pane(
        s,
        [232, 128, 58],
        Vec3::new(p.x, 0.1, p.y - 2.03),
        Vec2::NEG_Y,
        [1.6, 1.5],
    );
    if lit {
        smoke(s, Vec3::new(p.x, 3.4, p.y), 1.);
    }
}

/// A ship with both ends the same, so that it needn't turn round.
fn ship(s: &mut Site, planks: bool) {
    let ring = |k: f32, w: f32| -> Vec<Vec2> {
        [
            (-1., 0.),
            (-0.6, -0.72),
            (0., -1.),
            (0.6, -0.72),
            (1., 0.),
            (0.6, 0.72),
            (0., 1.),
            (-0.6, 0.72),
        ]
        .map(|(a, b)| Vec2::new(8. * k * a, w * b))
        .to_vec()
    };
    s.polygon(OAK, &ring(0.8, 1.3), 0.62, 1.2);
    s.polygon([128, 92, 62], &ring(1., 2.2), 1.1, 2.1);
    s.polygon([172, 140, 100], &ring(0.92, 1.9), 2., 2.14);
    for e in [-1., 1.] {
        s.beam(
            OAK,
            Vec3::new(7.6 * e, 1.4, 0.),
            Vec3::new(9.2 * e, 3.9, 0.),
            0.3,
        );
    }
    if planks {
        // They're in the middle of mending it.
        for i in 0..5 {
            s.block(
                [186, 152, 110],
                [-3. + 0.6 * i as f32, 4.4, 0.4, 4.],
                0.6,
                0.8,
            );
        }
    } else {
        s.beam(OAK, Vec3::new(0., 1.4, 0.), Vec3::new(0., 9.4, 0.), 0.2);
        s.beam(OAK, Vec3::new(0., 8.6, -4.), Vec3::new(0., 8.6, 4.), 0.14);
        s.beam(
            [206, 196, 172],
            Vec3::new(0., 8.2, -3.8),
            Vec3::new(0., 8.2, 3.8),
            0.5,
        );
    }
}
