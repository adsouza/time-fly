//! Nemrut Dağ: the tomb of Antiochos I of Commagene, a mountain top heaped 50 m higher with broken
//! stone, and his gods seated in a row on each side.
use super::*;

const GRAVEL: Colour = [190, 182, 164];
const LIMESTONE: Colour = [214, 204, 180];
/// Where each row of gods sits, from the middle.
const EAST: f32 = 77.;
const WEST: f32 = 79.;

/// The head: round-faced, with the king's or the gods' pointed cap, or a turreted crown.
fn head(s: &mut Site, at: Vec3, scale: f32, god: usize) {
    let h = scale;
    s.roundel(
        LIMESTONE,
        [at.x, at.z],
        &[
            (0.34 * h, at.y),
            (0.42 * h, at.y + 0.18 * h),
            (0.44 * h, at.y + 0.5 * h),
            (0.4 * h, at.y + 0.72 * h),
        ],
    );
    s.block(
        LIMESTONE,
        [at.x + 0.42 * h, at.z, 0.14 * h, 0.14 * h],
        at.y + 0.3 * h,
        at.y + 0.52 * h,
    );
    for z in [-0.17, 0.17] {
        s.block(
            DARK,
            [at.x + 0.42 * h, at.z + z * h, 0.05 * h, 0.13 * h],
            at.y + 0.5 * h,
            at.y + 0.56 * h,
        );
    }
    // Beards on Zeus and Heracles.
    if god == 2 || god == 4 {
        s.taper(
            WORN,
            [at.x + 0.3 * h, at.z, 0.36 * h, 0.5 * h],
            at.y - 0.12 * h,
            at.y + 0.28 * h,
            [0.42 * h, 0.62 * h],
        );
    }
    let y = at.y + 0.72 * h;
    if god == 1 {
        s.roundel(
            LIMESTONE,
            [at.x, at.z],
            &[(0.4 * h, y), (0.47 * h, y + 0.34 * h)],
        );
    } else {
        s.roundel(
            LIMESTONE,
            [at.x, at.z],
            &[
                (0.45 * h, y),
                (0.32 * h, y + 0.32 * h),
                (0.1 * h, y + 0.68 * h),
            ],
        );
    }
}

/// A god on a throne built up of great blocks, facing `+x`.
fn seated(s: &mut Site, z: f32, god: usize, whole: bool) {
    let c = LIMESTONE;
    let floor = 0.9;
    let tall = if god == 2 { 1.1 } else { 1. };
    let y = |v: f32| floor + v * tall;
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [-1.3, z, 3.4, 4.2], floor, y(2.4));
        s.block(
            c,
            [-2.6, z, 0.9, 4.2],
            y(2.4),
            y(if whole { 5.6 } else { 4.8 }),
        );
        s.block(c, [2.2, z, 1.2, 3.6], floor, floor + 0.45);
        for side in [-1., 1.] {
            s.block(c, [1.1, z + 0.75 * side, 1.4, 1.15], floor, y(2.5));
            s.block(c, [-0.1, z + 0.75 * side, 3.4, 1.25], y(2.1), y(3.1));
            s.block(c, [-0.9, z + 1.75 * side, 2.4, 0.7], y(2.4), y(3.5));
        }
        s.taper(c, [-1.2, z, 2., 2.9], y(3.1), y(5.5), [1.7, 3.3]);
        s.taper(c, [-1.2, z, 1.7, 3.2], y(5.5), y(5.95), [1., 1.1]);
        for side in [-1., 1.] {
            s.block(c, [-0.8, z + 1.7 * side, 1.4, 0.75], y(3.4), y(5.4));
        }
    });
    if whole {
        head(s, Vec3::new(-1.1, y(5.9), z), 1.95 * tall, god);
    }
}

/// The eagle or the lion that guards an end of the row.
fn guard(s: &mut Site, z: f32, eagle: bool, whole: bool) {
    let c = LIMESTONE;
    let floor = 0.9;
    s.with_finish(Finish::Stone, |s| {
        s.block(c, [-1.2, z, 2.6, 2.1], floor, floor + 0.8);
        s.taper(c, [-1.2, z, 2.2, 1.7], floor + 0.8, floor + 4., [1.3, 1.5]);
    });
    if !eagle {
        for side in [-0.5, 0.5] {
            s.beam(
                c,
                Vec3::new(0., floor + 0.8, z + side),
                Vec3::new(-0.6, floor + 3.2, z + side),
                0.3,
            );
        }
    }
    if whole {
        let r = if eagle { 0.72 } else { 1. };
        s.roundel(
            c,
            [-1., z],
            &[
                (0.7 * r, floor + 3.9),
                (r, floor + 4.5),
                (0.9 * r, floor + 5.2),
                (0., floor + 5.6),
            ],
        );
        s.taper(c, [-0.1, z, 0.9, 0.7], floor + 4.2, floor + 4.8, [0.5, 0.5]);
    }
}

fn row(s: &mut Site, whole: bool) {
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [-0.6, 0., 7.6, 41.], 0., 0.9);
    });
    for god in 0..5 {
        seated(s, 5. * (god as f32 - 2.), god, whole);
    }
    for side in [-1., 1.] {
        guard(s, side * 14.6, false, whole);
        guard(s, side * 18., true, whole);
    }
    // The heads stand in front, where they were set upright.
    if s.phase == Some("dug") {
        for god in 0..5 {
            let z = 5. * (god as f32 - 2.) + 0.6;
            head(s, Vec3::new(5.6, 0.2, z), 1.9, god);
        }
        for side in [-1., 1.] {
            s.roundel(
                LIMESTONE,
                [5.4, side * 15.],
                &[(0.7, 0.), (1., 0.8), (0.8, 1.6), (0., 2.)],
            );
        }
    }
    if s.phase == Some("fallen") {
        for god in 0..5 {
            let z = 5. * (god as f32 - 2.) + 2. * spread(god) - 1.;
            let x = 6. + 4. * spread(god + 9);
            s.placed(Vec2::new(x, z), 6. * spread(god + 3), |s| {
                // Fallen on their faces or half sunk.
                head(s, Vec3::new(0., -0.6, 0.), 1.9, god);
            });
        }
    }
}

pub(super) fn mound(s: &mut Site) {
    let whole = s.phase == Some("gods");
    let profile: &[(f32, f32)] = if whole {
        &[
            (72., 0.),
            (60., 7.5),
            (32., 28.),
            (12., 43.),
            (3., 49.4),
            (0., 50.),
        ]
    } else {
        &[
            (74., 0.),
            (60., 7.),
            (32., 26.5),
            (14., 41.),
            (5., 47.),
            (0., 48.6),
        ]
    };
    s.mound(GRAVEL, profile, 6.);
    s.placed(Vec2::new(EAST, 0.), 0., |s| row(s, whole));
    s.placed(Vec2::new(-WEST, 0.), PI, |s| row(s, whole));
    // The stepped altar for the fire, across the eastern court.
    s.with_finish(Finish::Stone, |s| {
        let steps = if whole { 5 } else { 4 };
        for i in 0..steps {
            let size = 15.7 - 1.7 * i as f32;
            let hi = 0.62 + 0.42 * i as f32;
            let lo = if i == 0 { 0. } else { hi - 0.42 };
            s.block(ASHLAR, [108., 0., size, size], lo, hi);
        }
        // Slabs carved with the king's forefathers, along both sides of each court.
        for (x0, n, way) in [(84., 9, 1.), (-86., 8, -1.)] {
            for side in [-1., 1.] {
                for i in 0..n {
                    let p = Vec2::new(x0 + way * 2.2 * i as f32, side * 21.5);
                    s.block(ASHLAR, [p.x, p.y, 1.9, 1.3], 0., 0.65);
                    let up = if whole || spread(i + 7) > 0.65 {
                        3.
                    } else {
                        1.1
                    };
                    s.block(LIMESTONE, [p.x, p.y, 1.5, 0.4], 0.65, up);
                }
            }
        }
    });
    if whole {
        s.taper(EARTH, [108., 0., 3., 3.], 2.3, 3., [1., 1.]);
    }
}
