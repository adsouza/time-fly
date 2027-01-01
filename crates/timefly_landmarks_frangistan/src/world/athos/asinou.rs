//! The painted church of Asinou in the Troodos hills: a low vault of 1105 that wears a second, steeper
//! roof against the snow, like a hat over a cap. `+x` is east.
use super::*;

const RUBBLE: Colour = [186, 160, 122];

pub(super) fn church(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(GRASS, [0., 0., 36., 26.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        s.block(RUBBLE, [2.6, 0., 11., 5.8], 0., 3.2);
        s.post(RUBBLE, Vec2::new(8.1, 0.), &[(2., 0.), (2., 2.8)], 12);
        for side in [-1., 1.] {
            for u in [-3.6, 0., 3.6] {
                s.block(RUBBLE, [2.6 + u, side * 3.1, 0.8, 0.8], 0., 2.8);
            }
        }
        if now {
            // The porch has a round end on each side, and a low dome under its roof.
            s.block(RUBBLE, [-5.4, 0., 5.2, 6.4], 0., 3.2);
            for side in [-1., 1.] {
                s.post(
                    RUBBLE,
                    Vec2::new(-5.4, side * 3.1),
                    &[(1.9, 0.), (1.9, 2.9)],
                    12,
                );
            }
        }
    });
    if now {
        for side in [-1., 1.] {
            s.steep(TILES, Vec2::new(-5.4, side * 3.1), [2.3, 2.8, 3.7], 12);
        }
    }
    s.steep(TILES, Vec2::new(8.1, 0.), [2.4, 2.7, 3.8], 12);
    let west = if now { -8.3 } else { -3.2 };
    let [l, x] = [8.7 - west, 0.5 * (8.7 + west)];
    s.with_finish(Finish::Timber, |s| {
        s.block(WOOD, [x, 0., l, 7.4], 3.1, 3.24);
    });
    s.ridged(TILES, [x, 0., l, 8.2], 3.2, 4.2);
    let door = Vec3::new(west + 0.25, LOW, 0.);
    s.light(OAK, door, Vec2::NEG_X, [1.3, 2.1], false);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        s.light(DARK, Vec3::new(4.4, 1.4, side * 2.94), v, [0.4, 0.9], false);
    }
    for (i, p) in [(-13., 8.), (13., 9.), (12., -9.), (-12., -9.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 7. + (i % 3) as f32, i);
    }
}
