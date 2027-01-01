//! Shulgan-Tash in the southern Urals: an arch thirty metres high in a white cliff, a blue pool that nobody
//! has found the bottom of, and red mammoths a long way in. `+z` is where the arch looks.
use super::*;

const LIME: Colour = [206, 198, 182];
const GREY: Colour = [168, 162, 150];
const MOSS: Colour = [120, 138, 86];
const SHADE: Colour = [86, 80, 76];
const DEEP: Colour = [42, 98, 128];
const RED: Colour = [168, 58, 44];

pub(super) fn cave(s: &mut Site) {
    let old = s.phase == Some("painted");
    s.block(GRASS, [0., 10., 92., 66.], 0., 0.62);
    // The cliff stands on both sides of the arch and over it.
    for (x, flip) in [(-30., 1.), (30., -1.)] {
        let line = |k: f32, back: f32| -> Vec<Vec2> {
            [
                (-18., -18.),
                (12., -19.),
                (15., -4.),
                (12., 8. - back),
                (-4., 11. - back),
                (-17., 4. - back),
            ]
            .map(|(a, b)| k * Vec2::new(flip * a, b))
            .to_vec()
        };
        s.placed(Vec2::new(x, -4.), 0., |s| {
            s.crag(
                &[GREY, LIME, GREY, LIME, MOSS],
                &[
                    (line(1., 0.), 0.),
                    (line(0.99, 0.6), 12.),
                    (line(0.96, 1.4), 24.),
                    (line(0.92, 2.), 36.),
                    (line(0.7, 3.), 42.),
                ],
                3.4,
                0.02,
            );
        });
    }
    let k = s.steps(10, 7, 5);
    let round = (0..=k).map(|i| {
        let v = Vec2::from_angle(std::f32::consts::PI * i as f32 / k as f32);
        Vec2::new(18. * v.x, 13. + 17. * v.y)
    });
    let feet = [18., -18.].map(|x| Vec2::new(x, 0.));
    let arch: Vec<_> = [feet[0]]
        .into_iter()
        .chain(round)
        .chain([feet[1]])
        .collect();
    // The hood of rock over it, deep and dark inside.
    for w in arch.windows(2) {
        let [a, b] = [w[0], w[1]];
        let top = 40.5;
        let z = 5.;
        let line = [
            Vec3::new(a.x, a.y, z),
            Vec3::new(b.x, b.y, z),
            Vec3::new(0.7 * b.x, 0.7 * b.y, -21.),
            Vec3::new(0.7 * a.x, 0.7 * a.y, -21.),
        ];
        let v = a + b;
        face(s.m.part(SHADE), &line, Vec3::new(-v.x, 26. - v.y, 0.));
        if a.y.min(b.y) < 1. {
            continue;
        }
        for (z, out, c) in [(5., 1., LIME), (-22., -1., GREY)] {
            let line =
                [(a.x, a.y), (a.x, top), (b.x, top), (b.x, b.y)].map(|(x, y)| Vec3::new(x, y, z));
            face(s.m.part(c), &line, Vec3::Z * out);
        }
        let roof = [
            Vec3::new(a.x, top, z),
            Vec3::new(b.x, top, z),
            Vec3::new(b.x, top, -22.),
            Vec3::new(a.x, top, -22.),
        ];
        face(s.m.part(MOSS), &roof, Vec3::Y);
    }
    s.block(DARK, [0., -20.6, 27., 0.8], 0., 21.);
    s.block(SHADE, [0., -8., 32., 25.], 0., 0.8);
    // The pool by the left wall and the stream that runs out of it.
    let pool: Vec<_> = (0..12)
        .map(|i| {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_6 * i as f32);
            Vec2::new(-8. + 5.4 * v.x, -1. + 4.2 * v.y)
        })
        .collect();
    s.polygon(DEEP, &pool, 0.5, 0.9);
    for w in [(-8., 2.), (-6., 12.), (-11., 22.), (-6., 32.), (-9., 42.)].windows(2) {
        let ends = [w[0], w[1]].map(|(x, z)| Vec3::new(x, 0.7, z));
        ribbon(s, DEEP, ends, 3.4);
    }
    mammoths(s);
    for i in 0..14 {
        let x = -40. + 6. * i as f32;
        if x.abs() < 20. && !old {
            s.tree(
                Vec2::new(x, -20. + (i % 2) as f32),
                41.,
                7. + (i % 3) as f32,
            );
        }
    }
    for i in 0..8 {
        let p = Vec2::new(-38. + 10.6 * i as f32, 20. + 6. * ((i * 3) % 4) as f32);
        s.boulder(
            LIME,
            Vec2::new(p.x * 0.9, p.y - 6.),
            0.3,
            1. + 0.4 * (i % 3) as f32,
        );
        if !old && p.x.abs() > 14. {
            tree(s, p, 8. + (i % 3) as f32, i);
        }
    }
    if old {
        // Fires, and people going in with lamps. They walked for half an hour to paint.
        for x in [4., 11.] {
            s.post(
                [222, 120, 48],
                Vec2::new(x, 6.),
                &[(0.7, 0.7), (0.4, 1.2), (0., 2.)],
                7,
            );
        }
        for i in 0..6 {
            let p = Vec2::new(2. + 2. * i as f32, 9. - 3. * (i % 3) as f32);
            s.figure(
                [[134, 100, 74], [160, 124, 92]][i % 2],
                p,
                0.8,
                if i == 4 { 1.1 } else { 1.7 },
            );
        }
    } else if s.phase != Some("quiet") {
        // A walk of planks with a rail, and a gate that keeps the breath of too many people out.
        s.block(LOG, [6., 14., 2.4, 44.], 0.6, 1.1);
        for x in [4.9, 7.1] {
            s.beam(LOG, Vec3::new(x, 2., -7.), Vec3::new(x, 2., 36.), 0.12);
            for z in bays(42., 9) {
                s.block(LOG, [x, 14. + z, 0.14, 0.14], 1., 2.);
            }
        }
        for x in bays(26., 13) {
            s.block([92, 98, 104], [x, -14., 0.16, 0.16], 0.6, 5.);
        }
        for i in 0..4 {
            let c = [
                [212, 92, 66],
                [72, 112, 152],
                [226, 186, 84],
                [104, 142, 92],
            ][i];
            s.figure(c, Vec2::new(6., 4. + 5. * i as f32), 1.1, 1.7);
        }
    }
}

/// Two mammoths and a horse in red on the back wall. The real ones are three hundred metres further in.
fn mammoths(s: &mut Site) {
    for (x, y, k) in [(-6., 4., 1.), (5.4, 6.6, 1.2), (3., 2., 0.8)] {
        let line = [
            (-2.6, 0.),
            (-2.7, 1.8),
            (-1.6, 2.7),
            (-0.4, 2.3),
            (0.6, 3.2),
            (1.7, 2.6),
            (2.2, 1.2),
            (2.4, 0.),
            (1.9, 0.),
            (1.5, 1.),
            (1.1, 0.),
            (0.5, 0.),
            (0.4, 1.),
            (-1.4, 1.),
            (-1.6, 0.),
        ]
        .map(|(a, b)| k * Vec2::new(a, b));
        s.relief(RED, Vec3::new(x, y, -20.18), Vec2::Y, &line, 0.06);
    }
}
