//! Urnes, the oldest church made of posts that's still up. The animals on its north door are biting each
//! other all the way round, and they came from the church before this one. `+x` is east.
use super::*;

const TAR: Colour = [96, 70, 54];
const PALE: Colour = [142, 112, 84];
const ROOF: Colour = [92, 80, 70];

pub(super) fn church(s: &mut Site) {
    let old = s.phase == Some("new");
    s.block(STONE, [-2.6, 0., 11., 8.8], 0., 0.7);
    // The nave: low walls round a tall middle.
    let c = [-2.6, 0., 10.4, 8.2];
    planks(s, c, [0.65, 4.4]);
    s.taper(ROOF, [-2.6, 0., 11.6, 9.4], 4.4, 6.9, [7.2, 4.8]);
    planks(s, [-2.6, 0., 6.9, 4.5], [6.6, 9.]);
    s.gabled(TAR, [-2.6, 0., 6.9, 4.4], [8.95, 12.4]);
    s.ridged(ROOF, [-2.6, 0., 7.7, 5.5], 8.9, 4.);
    if s.near() {
        for side in [-1., 1.] {
            for x in [-4.8, -2.6, -0.4] {
                s.medal(
                    DARK,
                    Vec3::new(x, 8., side * 2.3),
                    Vec2::new(0., side),
                    0.24,
                );
            }
        }
    }
    // The choir, longer once than it is now.
    let l = if old { 4.4 } else { 6.2 };
    let x = 2.6 + 0.5 * l;
    planks(s, [x, 0., l, 5.2], [0.65, 4.]);
    s.gabled(TAR, [x, 0., l, 5.1], [3.95, 7.8]);
    s.ridged(ROOF, [x, 0., l + 0.6, 6.2], 3.9, 4.4);
    door(s);
    if !old {
        // The windows and the little tower for the bells came later.
        for x in [-5.6, 0.2] {
            s.square_pane(WHITE, Vec3::new(x, 1.8, 4.18), Vec2::Y, [1.1, 1.4]);
            s.square_pane(PANE, Vec3::new(x, 1.95, 4.21), Vec2::Y, [0.8, 1.1]);
        }
        s.block(TAR, [-3.6, 0., 2.2, 2.2], 11., 14.8);
        for v in SIDES {
            s.square_pane(
                DARK,
                point(Vec2::new(-3.6, 0.) + 1.12 * v, 13.),
                v,
                [0.9, 1.2],
            );
        }
        s.taper(ROOF, [-3.6, 0., 2.8, 2.8], 14.7, 19., [0.1, 0.1]);
        s.rod(
            DARK,
            Vec3::new(-3.6, 18.8, 0.),
            Vec3::new(-3.6, 20.4, 0.),
            0.06,
        );
        wall(s);
    }
    // The porch at the west end.
    planks(s, [-8.8, 0., 2., 3.], [0.5, 2.9]);
    s.ridged(ROOF, [-8.8, 0., 2.6, 3.9], 2.9, 2.2);
    s.light(
        DARK,
        Vec3::new(-9.84, 0.65, 0.),
        Vec2::NEG_X,
        [1.2, 2.2],
        false,
    );
    for (i, (x, z)) in [(-24., -18.), (22., -20.), (26., 12.), (-26., 14.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + (i % 3) as f32, i);
    }
    folk(s, &[(-13., 1.), (-14., -1.), (2., -9.)], 0.62);
}

/// Walls of upright planks between sills and posts: `y` is the foot and the top.
fn planks(s: &mut Site, [x, z, l, w]: [f32; 4], y: [f32; 2]) {
    s.block(TAR, [x, z, l, w], y[0], y[1]);
    if !s.near() {
        return;
    }
    for a in [-0.5, 0.5] {
        for b in [-0.5, 0.5] {
            s.post(
                PALE,
                Vec2::new(x + a * l, z + b * w),
                &[(0.28, y[0]), (0.28, y[1])],
                7,
            );
        }
    }
    for v in SIDES {
        let (half, long) = if v.x != 0. {
            (0.5 * l, w)
        } else {
            (0.5 * w, l)
        };
        let p = Vec2::new(x, z) + (half + 0.03) * v;
        for t in crate::world::facade::bays(long, (long / 0.6) as usize) {
            let q = p + t * v.perp();
            s.block(tone(TAR, -12), [q.x, q.y, 0.1, 0.1], y[0] + 0.3, y[1] - 0.2);
        }
        for h in [y[0] + 0.15, y[1] - 0.12] {
            let half = 0.5 * long * v.perp();
            s.beam(PALE, point(p - half, h), point(p + half, h), 0.12);
        }
    }
}

/// The north door, carved with thin beasts and thinner snakes.
fn door(s: &mut Site) {
    let z = -4.14;
    let out = Vec2::NEG_Y;
    s.square_pane(PALE, Vec3::new(-1., 0.7, z - 0.02), out, [2.5, 3.6]);
    s.light(DARK, Vec3::new(-1., 0.7, z - 0.05), out, [0.8, 2.3], false);
    if !s.full() {
        return;
    }
    let n = 26;
    for k in 0..3 {
        let at = |i: usize| {
            let t = i as f32 / n as f32;
            let r = 0.86 + 0.18 * (9. * t + 2.1 * k as f32).sin();
            let a = PI * t;
            Vec3::new(
                -1. + r * a.cos(),
                1. + 2.9 * a.sin().max(0.).powf(0.6) + 0.12 * (13. * t).sin(),
                z - 0.12,
            )
        };
        for i in 0..n {
            s.rod(tone(PALE, 26), at(i), at(i + 1), 0.035);
        }
    }
}

/// A churchyard wall of flat stones.
fn wall(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(STONE, [0., side * 16., 40., 1.], 0., 1.3);
        s.block(
            STONE,
            [
                side * 20.,
                if side < 0. { -9.5 } else { 0. },
                1.,
                if side < 0. { 13. } else { 32. },
            ],
            0.,
            1.3,
        );
    }
    s.block(STONE, [-20., 9.5, 1., 13.], 0., 1.3);
    if s.near() {
        for i in 0..9 {
            s.block(
                STONE,
                [-14. + 3.4 * i as f32, 10. + 1.4 * (i % 2) as f32, 0.6, 0.2],
                0.,
                1.3,
            );
        }
    }
}
