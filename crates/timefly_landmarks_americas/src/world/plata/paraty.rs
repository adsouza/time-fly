//! Santa Rita at Paraty, down by the water. When the moon's full the sea comes in and has a look round the
//! streets, and then it goes home. `-x` is the bay.
use super::*;

const STONE: Colour = [186, 172, 148];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    s.block([112, 146, 84], [-28., 0., 18., 38.], 0., 0.63);
    plain_church(s, STONE, [-17., 14., 11., 9.4]);
    // The side with the porch.
    s.block(LIME, [0., 9.6, 28., 8.], 0., 6.);
    s.ridged(TILES, [0., 9.6, 29., 9.4], 5.9, 2.);
    for i in 0..4 {
        arch(
            s,
            STONE,
            Vec3::new(-10. + 6.4 * i as f32, 0.4, 13.63),
            Vec2::Y,
            [2.6, 3.4],
        );
    }
    front(s);
    // Paving stones as big as sheep, with a dip down the middle.
    for i in 0..s.steps(34, 18, 9) {
        let p = Vec2::new(
            -20. + 37. * (i % 17) as f32 / 16.,
            -11. - 3.2 * (i / 17) as f32,
        );
        s.boulder([164, 154, 142], p, 0.32, 0.6);
    }
    match phase {
        "gold" => {
            for i in 0..5 {
                super::super::antillas::mule(
                    s,
                    Vec2::new(-14. + 3.4 * i as f32, -12.6),
                    0.9,
                    Vec2::NEG_X,
                    Some([214, 176, 72]),
                );
            }
            folk(s, &[(-22., 3.), (-23., 4.), (-26., -7.), (-30., 9.)], 0.63);
        }
        "asleep" => {
            for (x, z) in [(-22., -8.), (-31., 10.), (-26., 14.), (-21., 13.)] {
                s.boulder([96, 128, 70], Vec2::new(x, z), 0.5, 1.1);
            }
            s.beam(
                OAK,
                Vec3::new(-34., 0.9, 7.),
                Vec3::new(-30., 1.2, 8.4),
                0.5,
            );
        }
        _ => {
            // Today's one of the days.
            s.block([92, 138, 142], [-1., -13., 42., 7.], 0., 0.86);
            s.placed(Vec2::new(6., -13.), 0.2, |s| {
                super::super::carib::boat(s, 4.6, 0.7)
            });
            folk(s, &[(-24., 3.), (-25., 4.), (-29., -8.), (-22., 10.)], 0.63);
        }
    }
    for (x, z) in [(-33., -15.), (-31., 16.)] {
        palm(s, Vec2::new(x, z), 0.5, 13.);
    }
}

fn front(s: &mut Site) {
    let x = -17.4;
    let out = Vec2::NEG_X;
    s.block(LIME, [x, 0., 1.8, 11.6], 0., 10.4);
    s.block(STONE, [x, 0., 2.2, 12.], 10., 10.6);
    s.taper(LIME, [x, 0., 1.5, 11.], 10.6, 15.4, [1.2, 1.4]);
    cross(s, Vec2::new(x, 0.), 15.3, 1.7);
    let f = x - 0.93;
    s.light(STONE, Vec3::new(f, 0.6, 0.), out, [3., 4.6], false);
    s.light(
        [146, 58, 48],
        Vec3::new(f - 0.06, 0.6, 0.),
        out,
        [2.1, 3.8],
        false,
    );
    for z in [-3.4, 0., 3.4] {
        s.light(STONE, Vec3::new(f, 6., z), out, [1.8, 2.9], false);
        s.light(
            [146, 58, 48],
            Vec3::new(f - 0.06, 6.2, z),
            out,
            [1.2, 2.4],
            false,
        );
    }
    s.medal(STONE, Vec3::new(f + 0.1, 12.4, 0.), out, 0.7);
    for z in [-5.6, 5.6] {
        s.block(STONE, [f + 0.1, z, 0.6, 0.8], 0., 10.);
        s.post(
            STONE,
            Vec2::new(x, z),
            &[(0.4, 10.6), (0.24, 11.6), (0.36, 12.), (0., 13.)],
            6,
        );
    }
    let p = Vec2::new(x + 1.8, 8.);
    s.block(LIME, [p.x, p.y, 4.4, 4.4], 0., 11.);
    s.block(STONE, [p.x, p.y, 4.9, 4.9], 10.6, 11.2);
    s.block(LIME, [p.x, p.y, 4., 4.], 11.2, 14.6);
    for v in SIDES {
        s.light(DARK, point(p + 2.03 * v, 11.8), v, [1.3, 2.2], false);
    }
    s.dome_on(LIME, [p.x, p.y], 14.6, 2., 1.9);
    s.post(STONE, p, &[(0.3, 16.4), (0.2, 17.4), (0., 17.8)], 6);
}
