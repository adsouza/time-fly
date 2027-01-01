//! The cathedral of the Mirozhsky Monastery in Pskov: a white cross with a big round head, so low by the
//! river that the water comes in. `+x` is where the apses look, east.
use super::*;

const WOODEN: Colour = [126, 112, 96];

pub(super) fn cathedral(s: &mut Site) {
    let first = s.phase == Some("first");
    let wall = if first { [226, 208, 186] } else { WHITE };
    let two = [wall, if first { LEAD } else { WOODEN }];
    s.block(GRASS, [2., -1., 44., 40.], 0., 0.62);
    // Two arms that cross, each under a gable.
    let c = Vec2::new(2., -1.);
    let hi = 11.4;
    for v in [Vec2::X, Vec2::Y] {
        let size = if v.x != 0. { [16., 7.2] } else { [7.2, 14.4] };
        s.block(wall, [c.x, c.y, size[0], size[1]], 0., hi);
        for k in [-1., 1.] {
            let half = 0.5 * if v.x != 0. { size[0] } else { size[1] };
            let end = c + k * half * v;
            let side = 3.6 * (k * v).perp();
            scallops(s, two, [end - side, end + side], k * v, hi, 1, half);
            for t in [-1.7, 1.7] {
                s.light(
                    DARK,
                    point(end + t * v.perp(), 6.),
                    k * v,
                    [0.8, 2.6],
                    false,
                );
            }
            s.light(DARK, point(end, 9.6), k * v, [0.9, 2.4], false);
        }
    }
    // The corners: low in the east, raised in the west not long after it was built.
    for z in [-1., 1.] {
        s.block(wall, [c.x + 5.4, c.y + 5.2 * z, 5., 4.], 0., 6.);
        s.taper(
            two[1],
            [c.x + 5.4, c.y + 5.2 * z, 5.6, 4.6],
            5.9,
            7.4,
            [3., 1.],
        );
        s.block(wall, [c.x - 5.6, c.y + 5.4 * z, 4.8, 3.8], 0., 10.6);
        s.taper(
            two[1],
            [c.x - 5.6, c.y + 5.4 * z, 5.4, 4.4],
            10.5,
            11.8,
            [3., 1.],
        );
    }
    apses(
        s,
        two,
        c.x + 7.9,
        &[(c.y - 5.2, 1.7, 5.), (c.y, 3.3, 8.6), (c.y + 5.2, 1.7, 5.)],
    );
    s.block(wall, [c.x, c.y, 7.6, 7.6], hi, hi + 3.8);
    let cap = if first { Cap::Lid } else { Cap::Onion };
    if first {
        drum(s, two, c, 3.5, [hi + 3.7, hi + 9.4], cap);
    } else {
        // A wide drum with a low roof, and an onion that is much too big for it.
        s.post(wall, c, &[(3.5, hi + 3.7), (3.5, hi + 9.4)], 14);
        for i in 0..8 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
            s.light(DARK, point(c + 3.46 * v, hi + 5.), v, [0.8, 3.4], false);
        }
        s.onion(WOODEN, c, hi + 9.3, [3.6, 7.6], 0.4);
        cross(s, c, hi + 16.4, 2.4);
        // The porch and the belfry of two arches on it.
        s.block(wall, [c.x - 11., c.y + 1., 6.4, 11.], 0., 5.4);
        s.gabled(WOODEN, [c.x - 11., c.y + 1., 7.2, 12.], [5.3, 7.6]);
        s.light(
            OAK,
            Vec3::new(c.x - 14.24, LOW, c.y + 1.),
            Vec2::NEG_X,
            [1.8, 3.],
            false,
        );
        for z in [-2.4, 0., 2.4] {
            s.block(wall, [c.x - 9., c.y + 1. + z, 1.4, 1.], 5.4, 10.6);
        }
        s.block(wall, [c.x - 9., c.y + 1., 1.5, 5.8], 10.5, 11.4);
        s.gabled(WOODEN, [c.x - 9., c.y + 1., 2.2, 6.6], [11.3, 12.8]);
        for z in [-1.2, 1.2] {
            s.post(
                GOLD,
                Vec2::new(c.x - 9., c.y + 1. + z),
                &[(0.6, 8.8), (0.3, 9.9)],
                8,
            );
        }
    }
    for (i, p) in [(-16., -16.), (18., -17.), (20., 14.), (-14., 16.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 7. + (i % 2) as f32, i);
    }
    if first {
        for i in 0..4 {
            s.figure(
                [54, 52, 56],
                Vec2::new(-12. + 2. * i as f32, 9. + i as f32),
                LOW,
                1.7,
            );
        }
    }
}
