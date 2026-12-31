//! The hospital and church of San Juan de Dios in Camagüey, and the big clay pots that everybody there kept
//! rain in. The front looks at the square, along `-x`.
use super::*;

const WALL: Colour = [226, 208, 166];
const TRIM: Colour = [246, 240, 224];

pub(super) fn hospital(s: &mut Site) {
    let late = s.phase == Some("tower");
    let front = -21.;
    s.block(PAVING, [front - 14., 0., 28., 62.], 0., 0.63);
    // The church is at the left end, and the wards go round a yard.
    s.block(WALL, [0., 17.5, 42., 11.], 0., 9.);
    s.ridged(TILES, [1.4, 17.5, 40.6, 12.8], 8.8, 5.);
    s.block(WALL, [front + 0.9, 17.5, 1.8, 11.4], 0., 11.);
    s.taper(WALL, [front + 0.9, 17.5, 1.8, 11.4], 11., 15., [1.8, 3.]);
    s.light(
        TRIM,
        Vec3::new(front - 0.05, 0.6, 17.5),
        Vec2::NEG_X,
        [4.2, 6.2],
        false,
    );
    s.light(
        OAK,
        Vec3::new(front - 0.1, 0.6, 17.5),
        Vec2::NEG_X,
        [3., 5.4],
        false,
    );
    if late {
        Tower {
            at: Vec2::new(front + 3., 17.5),
            half: 2.6,
            foot: 13.,
            wall: WALL,
            trim: TRIM,
            tiers: &[Tier(2.3, 5., 1), Tier(1.8, 3.8, 1)],
            bells: true,
            cap: (TRIM, 2.4),
        }
        .build(s);
        for y in [7.6, 10.4] {
            s.light(
                PANE,
                Vec3::new(front - 0.05, y, 17.5),
                Vec2::NEG_X,
                [1.2, 2.],
                false,
            );
        }
    } else {
        s.block(WALL, [front + 0.9, 9.4, 1.8, 4.], 9., 12.6);
        s.light(
            DARK,
            Vec3::new(front - 0.05, 9.8, 9.4),
            Vec2::NEG_X,
            [1.6, 2.2],
            false,
        );
    }
    for c in [
        [front + 4., -6., 8., 36.],
        [17., -6., 8., 36.],
        [0., -20.5, 28., 7.],
        [0., 8.6, 28., 7.],
    ] {
        s.block(WALL, c, 0., 8.4);
        s.ridged(
            TILES,
            [c[0], c[1], c[2] + 1.4, c[3] + 1.4],
            8.2,
            0.3 * c[2].min(c[3]),
        );
    }
    for i in 0..6 {
        let z = -21.4 + 5.6 * i as f32;
        for (y, h) in [(0.7, 3.2), (4.9, 2.6)] {
            s.light(
                TRIM,
                Vec3::new(front - 0.04, y, z),
                Vec2::NEG_X,
                [2.3, h + 0.4],
                false,
            );
            s.light(
                if i == 3 && y < 1. {
                    OAK
                } else {
                    [92, 118, 104]
                },
                Vec3::new(front - 0.09, y, z),
                Vec2::NEG_X,
                [1.6, h],
                false,
            );
        }
    }
    yard(s);
    for (i, (x, z)) in [
        (-24., -26.),
        (-26., -23.),
        (-25., 26.),
        (4., -4.),
        (6., -9.),
        (-6., -11.),
    ]
    .into_iter()
    .enumerate()
    {
        jar(s, Vec2::new(x, z), 1. + 0.12 * (i % 3) as f32);
    }
    // The houses over the square, in case it looks lonely.
    for i in 0..4 {
        let c = [front - 33., -21. + 14. * i as f32, 9., 13.4];
        let paint: Colour = [
            [214, 150, 116],
            [150, 178, 190],
            [232, 206, 128],
            [170, 190, 150],
        ][i];
        s.block(paint, c, 0., 5.);
        s.ridged(TILES, [c[0], c[1], 10.8, 14.], 4.9, 2.8);
        pane(
            s,
            OAK,
            Vec3::new(front - 28.5, 0.2, c[1]),
            Vec2::X,
            [1.6, 3.2],
        );
        for side in [-1., 1.] {
            pane(
                s,
                LIME,
                Vec3::new(front - 28.5, 0.9, c[1] + 4. * side),
                Vec2::X,
                [1.5, 2.6],
            );
        }
    }
    folk(
        s,
        &[
            (-26., 4.),
            (-27., 5.),
            (-34., -8.),
            (-30., 15.),
            (-38., 20.),
        ],
        0.63,
    );
}

/// The yard, with arches all the way round.
fn yard(s: &mut Site) {
    for (v, half) in [
        (Vec2::X, 13.),
        (Vec2::NEG_X, 13.),
        (Vec2::Y, 11.),
        (Vec2::NEG_Y, 11.),
    ] {
        for i in 0..5 {
            let q = Vec2::new(0., -6.) + (half - 0.05) * v + 4.2 * (i as f32 - 2.) * v.perp();
            for y in [0.5, 4.6] {
                s.light(DARK, point(q, y), -v, [2.8, 3.1], false);
            }
        }
    }
    for (x, z) in [(-7., -1.), (7., -1.), (0., -12.)] {
        s.tree(Vec2::new(x, z), 0., 5.);
    }
}

/// A *tinajón*, half in the ground. You're meant to come back to Camagüey if somebody gives you water from one.
fn jar(s: &mut Site, p: Vec2, r: f32) {
    let c = [172, 92, 62];
    s.post(
        c,
        p,
        &[
            (0.7 * r, 0.),
            (1.1 * r, 0.6 * r),
            (1.16 * r, 1.1 * r),
            (0.8 * r, 1.7 * r),
            (0.6 * r, 1.8 * r),
            (0.72 * r, 1.95 * r),
        ],
        s.steps(12, 8, 6),
    );
    s.post(DARK, p, &[(0.5 * r, 1.96 * r), (0., 1.97 * r)], 6);
}
