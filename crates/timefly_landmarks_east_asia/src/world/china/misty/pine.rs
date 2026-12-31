//! The Welcoming Pine on Huangshan. It's got one arm out, like somebody holding a door. `+x` is who it's
//! holding it for.
use super::*;

const GRANITE_BIG: Colour = [178, 164, 142];
const NEEDLES: Colour = [58, 88, 58];

pub(super) fn pine(s: &mut Site) {
    let phase = s.phase.unwrap_or("guard");
    s.crag(
        &[
            tone(GRANITE_BIG, -14),
            GRANITE_BIG,
            tone(GRANITE_BIG, 8),
            tone(GRANITE_BIG, -4),
        ],
        &[
            (ring([46., 40.], 1., 3), -5.),
            (ring([40., 34.], 1., 9), 9.),
            (ring([31., 26.], 1., 13), 17.),
            (ring([21., 17.], 1., 21), 21.),
        ],
        4.,
        0.05,
    );
    // The Jade Screen behind it, all in upright slabs.
    for i in 0..s.steps(9, 7, 5) {
        let x = -34. + 7. * i as f32;
        let h = 38. + 22. * odd(i + 4);
        s.placed(Vec2::new(x, -27. - 4. * odd(i + 40)), 0.1 * odd(i), |s| {
            s.taper(
                tone(GRANITE_BIG, 7 * (i as i32 % 3) - 7),
                [0., 0., 9.4, 15.],
                -2.,
                h,
                [5., 7.],
            );
        });
    }
    let size = match phase {
        "young" => 0.45,
        "monks" => 0.8,
        _ => 1.,
    };
    tree(s, size);
    for i in 0..s.steps(14, 9, 4) {
        let v = Vec2::from_angle(0.3 + 2.6 * odd(i + 60));
        let p = v * Vec2::new(36., 31.) * (0.82 + 0.2 * odd(i + 90));
        s.old_pine(p, 9., 4. + 4. * odd(i + 120), i);
    }
    let y = 21.;
    match phase {
        "monks" => {
            s.placed(Vec2::new(-10., -9.), 0., |s| {
                s.hall(TEMPLE, [0., 0., 9., 6.], y - 0.4, 3, [3., 2.6])
            });
            folk(s, &[(7., 6.), (9., 5.)], y);
        }
        "guard" => {
            // The tree has somebody to look after it, day and night. They know every twig.
            for w in [(-7., 6.), (6., 9.5), (9., 1.), (5., -7.)].windows(2) {
                let [a, b] = [w[0], w[1]].map(|(x, z)| Vec3::new(x, y + 1.1, z));
                s.rod([176, 170, 158], a, b, 0.09);
                for p in [a, b] {
                    s.beam([176, 170, 158], p - Vec3::Y * 1.6, p + Vec3::Y * 0.2, 0.14);
                }
            }
            s.block([176, 168, 150], [14., 4., 10., 12.], y - 6., y - 0.6);
            s.climb(
                [186, 178, 160],
                Vec3::new(38., 3., 8.),
                Vec3::new(18., y - 0.6, 6.),
                3.,
                0.,
            );
            let all: Vec<(f32, f32)> = (0..11)
                .map(|i| (10.6 + 3. * odd(i), -1. + 0.95 * i as f32))
                .collect();
            folk(s, &all, y - 0.6);
            folk(s, &[(5., 5.)], y);
        }
        _ => {}
    }
}

/// Flat on top, and two long arms on the one side, about halfway up.
fn tree(s: &mut Site, k: f32) {
    let y = 20.6;
    let n = s.steps(9, 7, 5);
    let up = |h: f32| y + k * h;
    let bends = [
        Vec3::new(0., up(0.), 0.),
        Vec3::new(0.3 * k, up(3.6), 0.2 * k),
        Vec3::new(-0.2 * k, up(6.6), 0.),
        Vec3::new(0.2 * k, up(9.4), -0.2 * k),
    ];
    for (i, w) in bends.windows(2).enumerate() {
        s.rod(
            BARK,
            w[0],
            w[1] + Vec3::Y * 0.1,
            k * (0.34 - 0.07 * i as f32),
        );
    }
    let mut shelf = |p: Vec3, r: f32| {
        s.post(
            tone(NEEDLES, (9. * odd((10. * (p.x + 40.)) as usize)) as i32 - 4),
            Vec2::new(p.x, p.z),
            &[
                (0.3 * r, p.y - 0.34 * r),
                (r, p.y - 0.18 * r),
                (0.8 * r, p.y),
                (0., p.y + 0.14 * r),
            ],
            n,
        );
    };
    let mut arms = Vec::new();
    for (h, x, z) in [
        (4.4, 7.6, 1.6),
        (5.2, 6.6, -1.8),
        (7., -2.6, 1.6),
        (8., 2.6, -1.8),
    ] {
        let a = Vec3::new(0., up(h - 0.5), 0.);
        let b = Vec3::new(k * x, up(h), k * z);
        arms.push((a, b));
        shelf(b, k * if x > 5. { 1.9 } else { 2. });
        if x > 5. {
            shelf(a.lerp(b, 0.62) + Vec3::Y * 0.2 * k, 1.5 * k);
        }
    }
    shelf(Vec3::new(0., up(9.9), 0.), 2.9 * k);
    shelf(Vec3::new(-1.6 * k, up(9.1), 0.8 * k), 2. * k);
    for (a, b) in arms {
        s.rod(BARK, a, b, 0.13 * k);
    }
}
