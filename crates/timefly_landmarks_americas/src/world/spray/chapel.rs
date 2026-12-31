//! The chapel in Yosemite Valley. It's brown and it's small, and everything behind it is a kilometre high.
//! `-x` is the door.
use super::*;

const BOARD: Colour = [122, 82, 58];
const TRIM: Colour = [232, 222, 198];
const SHAKE: Colour = [92, 84, 78];

pub(super) fn chapel(s: &mut Site) {
    let phase = s.phase.unwrap_or("raised");
    let foot = if phase == "raised" { 1.3 } else { 0.7 };
    let y = |h: f32| foot + h;
    s.block([116, 138, 84], [0., 0., 54., 44.], 0., LOW);
    s.block([150, 146, 140], [1., 0., 16.6, 8.8], 0., foot);
    s.block(BOARD, [1., 0., 16., 8.2], foot - 0.05, y(4.2));
    s.gabled(BOARD, [1., 0., 16., 8.2], [y(4.2), y(9.4)]);
    s.ridged(SHAKE, [1., 0., 17., 9.8], y(4.), 5.8);
    // The room on the side, for the coats, the books and the stove.
    s.block([150, 146, 140], [5., 6., 7.4, 5.4], 0., foot);
    s.block(BOARD, [5., 6., 7., 5.], foot - 0.05, y(3.2));
    s.ridged(SHAKE, [5., 5., 7.8, 8.4], y(3.1), 3.4);
    steeple(s, foot);
    for i in 0..4 {
        for side in [-1., 1.] {
            if side > 0. && i > 1 {
                continue;
            }
            let x = -4.2 + 3.6 * i as f32;
            s.light(
                TRIM,
                Vec3::new(x, y(1.1), 4.12 * side),
                Vec2::Y * side,
                [1.2, 2.5],
                true,
            );
            s.light(
                PANE,
                Vec3::new(x, y(1.25), 4.16 * side),
                Vec2::Y * side,
                [0.8, 2.1],
                true,
            );
        }
    }
    s.block([176, 160, 132], [-17., 0., 18., 1.8], 0.4, LOW + 0.1);
    folk(
        s,
        &[(-14., 0.5), (-15., -0.6), (-19., 0.), (-12., 7.)],
        LOW + 0.1,
    );
    for (i, (x, z)) in [
        (-20., -16.),
        (-6., -17.),
        (10., -16.),
        (21., -11.),
        (22., 9.),
        (12., 18.),
        (-8., 18.),
        (-22., 15.),
    ]
    .into_iter()
    .enumerate()
    {
        super::boreal::fir(s, Vec2::new(x, z), 0.3, 17. + 7. * odd(i));
    }
    if phase == "moved" {
        wagon_of_planks(s);
    }
}

/// A little tower over the door with a point on.
fn steeple(s: &mut Site, foot: f32) {
    let y = |h: f32| foot + h;
    s.block([150, 146, 140], [-8., 0., 3.6, 3.6], 0., foot);
    s.block(BOARD, [-8., 0., 3.2, 3.2], foot - 0.05, y(8.4));
    s.block(TRIM, [-8., 0., 3.6, 3.6], y(8.2), y(8.6));
    s.block(BOARD, [-8., 0., 2.4, 2.4], y(8.5), y(10.6));
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.light(
            DARK,
            point(Vec2::new(-8., 0.) + 1.22 * v, y(8.8)),
            v,
            [1.2, 1.6],
            true,
        );
    }
    s.taper(SHAKE, [-8., 0., 3.4, 3.4], y(10.5), y(16.4), [0.1, 0.1]);
    pane(
        s,
        TRIM,
        Vec3::new(-9.62, y(0.02), 0.),
        Vec2::NEG_X,
        [2., 2.9],
    );
    pane(
        s,
        [104, 62, 46],
        Vec3::new(-9.66, y(0.02), 0.),
        Vec2::NEG_X,
        [1.6, 2.6],
    );
    s.light(
        PANE,
        Vec3::new(-9.62, y(4.6), 0.),
        Vec2::NEG_X,
        [0.9, 1.9],
        true,
    );
    for i in 0..3 {
        let top = foot * (3 - i) as f32 / 3.;
        s.block(
            [168, 150, 124],
            [-10. - 0.4 * i as f32, 0., 0.42, 2.4],
            0.,
            top.max(LOW + 0.05),
        );
    }
}

/// It came here in bits. There are some bits over.
fn wagon_of_planks(s: &mut Site) {
    s.placed(Vec2::new(-13., -9.), 0.5, |s| {
        for i in 0..4 {
            s.block(
                tone(BOARD, 14 * (i % 2)),
                [0.2 * i as f32, 0., 5. - 0.3 * i as f32, 1.5],
                0.5 + 0.22 * i as f32,
                0.74 + 0.22 * i as f32,
            );
        }
    });
}
