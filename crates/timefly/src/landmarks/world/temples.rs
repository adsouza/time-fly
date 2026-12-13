//! Temple precincts and their local changes in relief.
use super::*;
use castles::GOLD;
const ROCK: Colour = [125, 104, 89];
const OXIDE: Colour = [161, 52, 32];

pub(super) fn kailasa_ellora(s: &mut Site) {
    // U-shaped scarp around the excavated court. The fourth side opens west.
    s.block(STONE, [0., 0., 62., 92.], 0., 0.7);
    s.block(ROCK, [0., -42., 62., 8.], 0., 32.);
    for sign in [-1., 1.] {
        s.taper(ROCK, [sign * 27., -2., 8., 88.], 0., 29., [6., 84.]);
        for i in 0..13 {
            let z = -35. + 6. * i as f32;
            s.block(DARK, [sign * 23., z, 0.6, 4.], 1., 7.);
            s.block(STONE, [sign * 23., z + 2., 1.8, 1.], 1., 9.);
        }
        s.taper(STONE, [sign * 15., 20., 2., 2.], 0., 15., [1., 1.]);
        s.block(ROCK, [sign * 15., 20., 2.6, 2.6], 15., 16.);
    }
    for (z, w, d) in [(-14., 28., 39.), (20., 13., 13.), (40., 35., 8.)] {
        s.block(ROCK, [0., z, w, d], 0., 7.);
        s.block(STONE, [0., z, w - 3., d - 3.], 7., 13.);
        s.block(PALE, [0., z, w, d], 13., 14.);
        s.colonnade(ROCK, [0., z + d * 0.5 - 1., w - 2.], 7., 13., 6, 0.95);
    }
    s.block(ROCK, [0., 20., 4., 36.], 6., 8.);
    for j in 0..5 {
        let w = 18. - j as f32 * 2.8;
        let y = 14. + j as f32 * 3.;
        s.taper(STONE, [0., -22., w, w], y, y + 3., [w - 3., w - 3.]);
        s.block(ROCK, [0., -22., w + 0.4, w + 0.4], y, y + 0.65);
    }
    s.dome_on(STONE, [0., -22.], 29., 3.8, 3.);
}
pub(super) fn wat_arun(s: &mut Site) {
    for (x, z, k) in [
        (0., 0., 1.),
        (-30., -30., 0.45),
        (30., -30., 0.45),
        (-30., 30., 0.45),
        (30., 30., 0.45),
    ] {
        for i in 0..4 {
            let w = (43. - 6. * i as f32) * k;
            let y = i as f32 * 6. * k;
            s.block(WHITE, [x, z, w, w], y, y + 5. * k);
            s.block(
                [87, 139, 125],
                [x, z, w + 0.5, w + 0.5],
                y + 5. * k,
                y + 6. * k,
            );
        }
        s.turn(
            WHITE,
            [x, z],
            &[
                (11. * k, 24. * k),
                (9. * k, 39. * k),
                (4. * k, 57. * k),
                (0., 65. * k),
            ],
        );
        for i in 0..10 {
            let r = (11.8 - 0.74 * i as f32) * k;
            let y = (25. + 3.3 * i as f32) * k;
            s.roundel(
                if i % 2 == 0 { PALE } else { [183, 119, 74] },
                [x, z],
                &[(r, y), (r, y + 1. * k)],
            );
        }
        s.roundel(GOLD, [x, z], &[(1.8 * k, 61. * k), (0., 70. * k)]);
    }
    s.stairs([0., 19., 5., 18.], 0., 24.);
}
