//! The officers' house at the ESMA, as it is now, with glass in front of it. Nothing that happened in it is
//! drawn. `+x` is the side the wings are on.
use super::*;

const WALL: Colour = [232, 228, 218];

pub(super) fn building(s: &mut Site) {
    s.block(PAVING, [24., 0., 16., 66.], 0., 0.63);
    let high = 10.4;
    s.block(WALL, [-10., 0., 12., 64.], 0., high);
    s.hipped(TILES, [-10., 0., 13.4, 65.4], [high - 0.1, high + 3.6]);
    for z in [-25.6, 0., 25.6] {
        s.block(WALL, [6.4, z, 21., 12.6], 0., high);
        s.hipped(TILES, [5.6, z, 23.4, 14.], [high - 0.1, high + 3.4]);
        for k in 0..3 {
            for i in 0..4 {
                for side in [-1., 1.] {
                    let q = Vec3::new(0. + 4.4 * i as f32, 1.2 + 3.3 * k as f32, z + 6.33 * side);
                    pane(s, PANE, q, Vec2::new(0., side), [1.3, 1.7]);
                }
            }
            for i in 0..3 {
                if z != 0. {
                    pane(
                        s,
                        PANE,
                        Vec3::new(16.93, 1.2 + 3.3 * k as f32, z - 3.8 + 3.8 * i as f32),
                        Vec2::X,
                        [1.3, 1.7],
                    );
                }
            }
        }
    }
    for k in 0..3 {
        for i in 0..14 {
            pane(
                s,
                PANE,
                Vec3::new(-16.03, 1.2 + 3.3 * k as f32, -28.6 + 4.4 * i as f32),
                Vec2::NEG_X,
                [1.3, 1.7],
            );
        }
    }
    // Sheets of glass across the front, with faces on them, very faint.
    for i in 0..6 {
        let z = -8.4 + 3.36 * i as f32;
        s.block([168, 196, 204], [19.6, z, 0.14, 3.2], 0.6, 9.2);
        if s.near() {
            for j in 0..4 {
                for k in 0..3 {
                    s.medal(
                        [206, 220, 224],
                        Vec3::new(19.69, 2.1 + 2. * j as f32, z - 1. + k as f32),
                        Vec2::X,
                        0.36,
                    );
                }
            }
        }
    }
    for side in [-1., 1.] {
        s.beam(
            [120, 126, 130],
            Vec3::new(19.6, 0.6, 10.2 * side),
            Vec3::new(19.6, 9.3, 10.2 * side),
            0.1,
        );
    }
    s.beam(
        [120, 126, 130],
        Vec3::new(19.6, 9.3, -10.2),
        Vec3::new(19.6, 9.3, 10.2),
        0.1,
    );
    for (x, z) in [
        (30., -28.),
        (31., 28.),
        (-24., -18.),
        (-24., 6.),
        (-25., 24.),
    ] {
        s.tree(Vec2::new(x, z), 0., 11.);
    }
    folk(s, &[(26., 3.), (27., -4.), (25., 12.)], 0.63);
}
