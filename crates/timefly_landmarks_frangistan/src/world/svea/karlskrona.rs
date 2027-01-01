//! The great square of Karlskrona, on an island, where the navy lived: a church with two towers for the
//! people who spoke Swedish, and a round one for those who spoke German. `+x` is a little south of east.
use super::*;

const WALL: Colour = [224, 172, 108];
const ROSE: Colour = [216, 158, 122];
const TRIM: Colour = [232, 222, 202];
const ROOF: Colour = [96, 104, 106];

pub(super) fn square(s: &mut Site) {
    s.block(COBBLES, [0., 0., 172., 26.], 0., 0.63);
    s.block(COBBLES, [-10., 26., 60., 60.], 0., 0.64);
    trinity(s);
    let done = s.phase == Some("towers");
    fredrik(s, done);
    if done {
        folk(
            s,
            &[
                (0., 2.),
                (1.4, 3.),
                (-20., 20.),
                (30., 6.),
                (31., 7.),
                (-40., 4.),
            ],
            0.64,
        );
    } else {
        for i in 0..4 {
            s.block(
                STONE,
                [20. + 4. * i as f32, -4., 2.6, 1.6],
                0.5,
                1.5 + 0.4 * (i % 2) as f32,
            );
        }
        folk(
            s,
            &[(24., -8.), (26., -7.), (30., -9.), (-40., 6.), (-41., 7.)],
            0.63,
        );
    }
}

/// The church of Fredrik, long, yellow and flat on top, with two square towers at its west end.
fn fredrik(s: &mut Site, done: bool) {
    let z = -38.;
    s.block(STONE, [62., z, 53., 29.], 0., 1.6);
    if !done {
        // They'd begun it eight years before, and had a lot of scaffolding.
        for (c, h) in [
            ([62., z - 13., 50., 2.], 7.),
            ([62., z + 13., 50., 2.], 5.4),
            ([87., z, 2., 26.], 8.),
            ([38., z, 2., 26.], 4.4),
        ] {
            s.block(WALL, c, 1.5, h);
        }
        for i in 0..6 {
            let x = 39. + 9. * i as f32;
            s.beam(
                LOG,
                Vec3::new(x, 0.4, z + 15.4),
                Vec3::new(x, 10., z + 15.4),
                0.2,
            );
        }
        for y in [4., 7.6] {
            s.block(LOG, [62., z + 15., 48., 1.4], y, y + 0.2);
        }
        return;
    }
    let c = [66., z, 43., 28.];
    s.block(WALL, c, 1.5, 15.4);
    s.block(TRIM, [66., z, 44., 29.], 15., 16.2);
    s.hipped(ROOF, [66., z, 43.6, 28.6], [16.2, 20.4]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for (i, x) in crate::world::facade::bays(42., 7).enumerate() {
            let p = Vec2::new(66. + x, z + 14. * side);
            s.light(TRIM, point(p, 3.6), v, [3., 8.4], false);
            s.light(PANE, point(p + 0.05 * v, 3.9), v, [2.4, 7.7], false);
            if i > 0 {
                s.block(TRIM, [66. + x - 3., z + 14.2 * side, 0.9, 0.5], 1.6, 15.2);
            }
        }
    }
    s.light(PANE, Vec3::new(87.5, 4., z), Vec2::X, [3., 8.6], false);
    s.block(WALL, [41.5, z, 7., 14.], 1.5, 17.);
    s.gabled(TRIM, [41.4, z, 8., 15.], [16.8, 20.]);
    s.light(OAK, Vec3::new(37.96, 1.6, z), Vec2::NEG_X, [3., 6.], false);
    s.stairs([35.8, z, 3.6, 10.], 0., 1.5);
    for side in [-1., 1.] {
        let p = Vec2::new(41.5, z + 10.4 * side);
        for (half, lo, hi) in [(4.2, 0.5, 16.2), (3.8, 16.1, 25.6), (3.2, 25.5, 32.)] {
            let d = 2. * half;
            s.block(WALL, [p.x, p.y, d, d], lo, hi);
            s.block(TRIM, [p.x, p.y, d + 0.8, d + 0.8], hi - 0.5, hi + 0.1);
            for v in SIDES {
                s.light(
                    DARK,
                    point(p + half * v, lo + 0.36 * (hi - lo)),
                    v,
                    [1.8, 0.45 * (hi - lo)],
                    false,
                );
                for e in [-1., 1.] {
                    let q = p + (half + 0.05) * v + e * (half - 0.45) * v.perp();
                    s.block(TRIM, [q.x, q.y, 0.7, 0.7], lo + 0.6, hi - 0.4);
                }
            }
        }
        s.post(
            COPPER,
            p,
            &[
                (4.2, 32.),
                (3.6, 34.2),
                (1.6, 36.2),
                (1.2, 37.4),
                (0.2, 38.6),
                (0., 40.2),
            ],
            8,
        );
        s.post(GOLD, p, &[(0.4, 39.8), (0.5, 40.4), (0., 41.)], 6);
    }
}

/// The church of the Trinity: a round room under a dome, with a porch of columns on three sides.
fn trinity(s: &mut Site) {
    let p = Vec2::new(-68., 32.);
    let n = s.steps(28, 16, 10);
    s.post(STONE, p, &[(16.2, 0.), (16.2, 1.4)], n);
    s.post(ROSE, p, &[(15., 1.3), (15., 13.)], n);
    s.post(TRIM, p, &[(15.6, 12.6), (15.6, 13.8)], n);
    s.post(ROOF, p, &[(15.6, 13.8), (12.6, 15.6)], n);
    s.post(ROSE, p, &[(12.4, 14.6), (12.4, 17.6)], n);
    s.post(
        ROOF,
        p,
        &[
            (13., 17.5),
            (11.8, 21.4),
            (8.6, 25.),
            (4., 27.2),
            (0., 27.8),
        ],
        n,
    );
    s.post(TRIM, p, &[(1.6, 27.2), (1.6, 29.6)], 8);
    s.post(COPPER, p, &[(2., 29.5), (0.9, 31.), (0., 32.4)], 8);
    s.post(GOLD, p, &[(0.3, 32.), (0.4, 32.6), (0., 33.2)], 6);
    for (i, v) in SIDES.into_iter().enumerate() {
        s.placed(p + 15. * v, facing(v), |s| {
            s.block(ROSE, [0., -1., 13., 6.], 0.4, 11.2);
            s.gabled(TRIM, [0., 0.8, 14., 7.4], [11.1, 14.4]);
            for x in [-5.4, -2.6, 2.6, 5.4] {
                s.post(
                    TRIM,
                    Vec2::new(x, 3.4),
                    &[(0.6, 0.4), (0.5, 11.2)],
                    s.steps(8, 6, 4),
                );
            }
            let c = if i == 0 { PANE } else { OAK };
            s.light(c, Vec3::new(0., 1.3, 2.), Vec2::Y, [2.6, 6.], false);
            s.block(STONE, [0., 3.6, 13., 3.], 0., 1.1);
        });
    }
    if s.near() {
        for i in 0..8 {
            let v = Vec2::from_angle(0.25 * PI * (i as f32 + 0.5));
            s.light(PANE, point(p + 14.95 * v, 4.), v, [2., 6.4], false);
            s.light(PANE, point(p + 12.35 * v, 15.6), v, [1.2, 1.7], false);
        }
    }
}
