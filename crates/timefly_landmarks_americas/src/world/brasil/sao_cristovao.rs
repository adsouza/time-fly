//! São Francisco square at São Cristóvão. For sixty years Portugal belonged to Spain, so somebody measured
//! this out by the Spanish rule book. `+x` is the friars' end.
use super::*;

const SAND: Colour = [204, 176, 132];

pub(super) fn square(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block([184, 172, 154], [0., 0., 73., 51.], 0., 0.63);
    s.block(SAND, [-4., 0., 2.4, 2.4], 0.6, 1.4);
    s.block(SAND, [-4., 0., 1.6, 1.6], 1.4, 2.6);
    s.block(SAND, [-4., 0., 0.5, 0.5], 2.6, 7.6);
    s.block(SAND, [-4., 0., 2.8, 0.5], 6., 6.5);
    if phase == "ruled" {
        for (x, z) in [
            (-28., -20.),
            (-10., -21.),
            (12., -20.),
            (28., -19.),
            (-26., 20.),
            (0., 21.),
            (22., 20.),
        ] {
            hut(s, [x, z, 9., 6.], 0.6, 2.6);
        }
        // String and pegs. They've got the book open.
        for (a, b) in [
            ((-34., -14.), (34., -14.)),
            ((34., -14.), (34., 14.)),
            ((34., 14.), (-34., 14.)),
            ((-34., 14.), (-34., -14.)),
        ] {
            s.rod(
                LIME,
                Vec3::new(a.0, 1.1, a.1),
                Vec3::new(b.0, 1.1, b.1),
                0.04,
            );
            s.beam(
                OAK,
                Vec3::new(a.0, 0.6, a.1),
                Vec3::new(a.0, 1.5, a.1),
                0.08,
            );
        }
        folk(
            s,
            &[(-30., -12.), (-29., -11.), (6., 4.), (30., 10.), (-10., 8.)],
            0.63,
        );
        return;
    }
    // The friars: a church with a big curly gable, and a long house with arches.
    s.placed(Vec2::new(68., 26.), 0., |s| {
        plain_church(s, SAND, [-20., 18., 13., 12.]);
        gable(s, -21., 13.);
    });
    s.placed(Vec2::new(62., -4.), 0., |s| {
        s.block(WHITE, [0., 0., 28., 40.], 0., 8.2);
        for side in [-1., 1.] {
            s.ridged(TILES, [0., 15.5 * side, 29., 9.], 8.1, 2.4);
            s.placed(Vec2::new(9.5 * side, 0.), 0.5 * PI, |s| {
                s.ridged(TILES, [0., 0., 24., 9.], 8.1, 2.4)
            });
        }
        for i in 0..8 {
            let z = -16.8 + 4.8 * i as f32;
            s.light(
                SAND,
                Vec3::new(-14.04, 0.6, z),
                Vec2::NEG_X,
                [3.4, 3.7],
                false,
            );
            s.light(
                DARK,
                Vec3::new(-14.1, 0.6, z),
                Vec2::NEG_X,
                [2.6, 3.2],
                false,
            );
            sash(s, SAND, Vec3::new(-14.04, 5.3, z), Vec2::NEG_X, [1.4, 1.9]);
        }
    });
    let far = [
        [LIME, SAND],
        [[232, 206, 138], LIME],
        [[214, 158, 132], LIME],
        [[168, 190, 196], LIME],
    ];
    for (i, c) in far.into_iter().enumerate() {
        let x = -26. + 17.4 * i as f32;
        town_house(s, c, [x, 33., 16.4, 12.], 1 + usize::from(i == 1), 5);
        town_house(
            s,
            far[(i + 2) % 4],
            [x, -33., 16.4, 12.],
            1 + usize::from(i == 2),
            5,
        );
    }
    s.placed(Vec2::new(-51., 5.), 0.5 * PI, |s| {
        town_house(s, [[238, 226, 196], SAND], [0., 0., 30., 14.], 2, 9)
    });
    if phase == "now" {
        folk(
            s,
            &[
                (-6., 4.),
                (-7., 5.),
                (10., -8.),
                (20., 12.),
                (-22., -14.),
                (4., 14.),
                (28., -2.),
                (-1., -3.),
            ],
            0.63,
        );
    } else {
        folk(
            s,
            &[
                (-8., 3.),
                (-9., 4.),
                (-14., -18.),
                (-13., -17.),
                (16., 6.),
                (26., -14.),
            ],
            0.63,
        );
    }
}

/// A gable with scrolls, and three arches under it.
fn gable(s: &mut Site, x: f32, w: f32) {
    s.block(WHITE, [x, 0., 2.4, w], 0., 13.);
    s.block(SAND, [x, 0., 2.8, w + 0.6], 12.6, 13.2);
    s.taper(WHITE, [x, 0., 2., w - 1.], 13.2, 18.6, [1.6, 2.]);
    cross(s, Vec2::new(x, 0.), 18.4, 2.);
    let out = Vec2::NEG_X;
    let f = x - 1.24;
    for z in [-4., 0., 4.] {
        s.light(SAND, Vec3::new(f, 0.6, z), out, [3.4, 5.2], false);
        s.light(DARK, Vec3::new(f - 0.06, 0.6, z), out, [2.5, 4.5], false);
        sash(s, SAND, Vec3::new(f, 8., z), out, [1.4, 2.4]);
    }
    s.medal(SAND, Vec3::new(f + 0.2, 14.9, 0.), out, 1.2);
    for side in [-1., 1.] {
        s.post(
            SAND,
            Vec2::new(x, (0.5 * w - 0.4) * side),
            &[(0.5, 13.2), (0.3, 14.6), (0.5, 15.2), (0., 16.6)],
            6,
        );
    }
}
