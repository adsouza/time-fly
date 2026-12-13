//! Prayer halls, courtyards and minarets.
use super::*;
use castles::GOLD;
const JADE: Colour = [34, 123, 100];
const BLUE: Colour = [43, 137, 166];
const SAND: Colour = [197, 151, 98];

pub(super) fn samarra(s: &mut Site) {
    s.block(SAND, [0., -34., 158., 240.], 0., 0.65);
    for side in [-1., 1.] {
        s.block([177, 125, 77], [side * 78., -34., 3., 240.], 0., 10.);
        for x in [-43., 43.] {
            s.block([177, 125, 77], [x, -34. + 119. * side, 72., 3.], 0., 10.);
        }
        for i in 0..=14 {
            s.roundel(
                SAND,
                [side * 79., -153. + 17. * i as f32],
                &[(2.8, 0.), (2.3, 10.3)],
            );
        }
        for i in 1..9 {
            s.roundel(
                SAND,
                [-79. + 17.55 * i as f32, -34. + 120. * side],
                &[(2.8, 0.), (2.3, 10.3)],
            );
        }
        if s.phase.is_some() {
            s.block(PALE, [side * 62., -34., 28., 232.], 1., 10.5);
        }
    }
    if s.phase.is_some() {
        s.block(PALE, [0., -122., 98., 59.], 0., 11.);
    }
    s.block(SAND, [0., 130., 33., 33.], 0., 4.);
    s.turn(
        [172, 115, 74],
        [0., 130.],
        &[(12., 4.), (3.6, 47.), (3.6, 52.)],
    );
    let n = s.steps(150, 85, 45);
    let path = |u: f32, v: f32| {
        point(
            Vec2::new(0., 130.) + Vec2::from_angle(u * 5. * TAU) * (11.7 - 8.5 * u + 3.8 * v),
            4. + 43. * u,
        )
    };
    s.shell(PALE, n, 1, path);
    s.shell(SAND, n, 1, |u, v| {
        path(u, 1.) - Vec3::Y * (v * 6.).min(43. * u)
    });
}
pub(super) fn hassan_ii(s: &mut Site) {
    s.block(PALE, [0., 0., 216., 156.], -2., 2.);
    s.block([212, 192, 152], [0., -18., 192., 102.], 2., 30.);
    for x in [-69., 0., 69.] {
        let w = if x == 0. { 86. } else { 52. };
        let h = if x == 0. { 51. } else { 42. };
        s.taper(JADE, [x, -18., w, 103.], 30., h, [2., 78.]);
        s.block(GOLD, [x, -18., 1., 78.], h, h + 0.7);
    }
    for i in -6..=6 {
        let x = i as f32 * 14.;
        s.block(DARK, [x, 33., 9., 1.], 2., 18.);
        s.taper(DARK, [x, 33., 9., 1.], 18., 24., [1., 1.]);
        s.block(WHITE, [x, 34., 12., 2.], 25., 27.);
    }
    s.block(WHITE, [81., 49., 26., 26.], 0., 155.);
    for sign in [-1., 1.] {
        s.block(JADE, [81., 49. + 13. * sign, 15., 0.6], 37., 138.);
        s.block(JADE, [81. + 13. * sign, 49., 0.6, 15.], 37., 138.);
        for i in 0..9 {
            let y = 39. + 11. * i as f32;
            for d in [-7., 7.] {
                s.rod(
                    PALE,
                    Vec3::new(81. + d, y, 49. + 13.2 * sign),
                    Vec3::new(81. - d, y + 11., 49. + 13.2 * sign),
                    0.68,
                );
            }
        }
    }
    s.block(JADE, [81., 49., 28., 28.], 150., 155.);
    s.block(PALE, [81., 49., 15., 15.], 155., 188.);
    s.taper(JADE, [81., 49., 17., 17.], 188., 196., [2., 2.]);
    s.roundel(
        GOLD,
        [81., 49.],
        &[(1., 196.), (3., 199.), (1., 203.), (0., 210.)],
    );
}
