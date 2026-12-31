//! The Bock at Luxembourg: a tongue of rock over the Alzette with a castle on it that grew for nine
//! hundred years into the strongest fortress north of the Alps. It was pulled down by treaty so that
//! nobody would fight over it; the galleries inside the rock could not be. `+x` runs out along the
//! rock from the town, and `+z` is south.
use super::*;

const ROCK: Colour = [176, 156, 122];
const STONE: Colour = [204, 184, 148];
const WALL: Colour = [214, 198, 164];
const HIGH: f32 = 26.;
const HALF: f32 = 80.;

/// Half of the rock's width at its top, `x` metres out from its middle.
fn half_wide(x: f32) -> f32 {
    12. - 4.5 * ((x + HALF) / (2. * HALF)) + 1.6 * (x * 0.13).sin()
}

pub(super) fn rock(s: &mut Site) {
    promontory(s);
    match s.phase {
        Some("castle") => castle(s),
        Some("fortress") => {
            ramparts(s);
            guns(s);
            bridge(s);
        }
        _ => {
            guns(s);
            bridge(s);
            ruins(s);
        }
    }
}

/// Three lumps of rock with cuts between them.
fn promontory(s: &mut Site) {
    let n = s.steps(16, 10, 6);
    for i in 0..n {
        let x = |i: usize| -HALF + 2. * HALF * i as f32 / n as f32;
        let mid = 0.5 * (x(i) + x(i + 1));
        let top = level(mid);
        let l = 2. * HALF / n as f32 + 0.6;
        let w = 2. * half_wide(mid);
        let lean = 3.4 + 1.2 * (mid * 0.21).sin();
        s.taper(
            ROCK,
            [mid, 0., l, w + 2. * lean],
            0.,
            0.4 * top,
            [l, w + 1.1 * lean],
        );
        s.taper(
            STONE,
            [mid, 0., l, w + 1.1 * lean],
            0.4 * top,
            0.8 * top,
            [l, w + 0.4],
        );
        s.block(ROCK, [mid, 0., l, w], 0.8 * top, top);
        if s.near() {
            // Ledges where the beds of sandstone come out.
            for (t, d) in [(0.4, 1.5), (0.62, 1.), (0.8, 0.7)] {
                s.block(
                    STONE,
                    [mid, 0., l, w + 2. * d * (1.2 - t) + lean],
                    t * top - 0.4,
                    t * top,
                );
            }
        }
        s.block(TURF, [mid, 0., l, w - 1.2], top, top + 0.24);
    }
}

fn level(x: f32) -> f32 {
    HIGH - if x > 52. {
        6.
    } else if x > 20. {
        2.4
    } else {
        0.
    }
}

/// The first castle, on what the Romans had left.
fn castle(s: &mut Site) {
    let y = HIGH;
    s.with_finish(Finish::Stone, |s| {
        for z in [-9., 9.] {
            s.block(WALL, [-42., z, 60., 1.6], y - 1., y + 6.);
            s.teeth(WALL, [-42., z, 60., 1.6], y + 6., 1.);
        }
        s.block(WALL, [-12., 0., 1.6, 18.], y - 1., y + 6.);
        s.block(WALL, [-72., 0., 5., 8.], y - 1., y + 11.);
        s.block(WALL, [-34., 0., 11., 11.], y - 1., y + 19.);
        s.teeth(WALL, [-34., 0., 11., 11.], y + 19., 1.2);
        s.block(WALL, [-54., -3.4, 16., 7.], y, y + 6.);
    });
    s.gabled(SLATE, [-54., -3.4, 16.6, 7.6], [y + 6., y + 10.4]);
    s.post(
        WALL,
        Vec2::new(-12., 8.),
        &[(3., y - 1.), (3., y + 9.)],
        s.steps(12, 8, 6),
    );
    s.steep(
        SLATE,
        Vec2::new(-12., 8.),
        [3.5, y + 9., y + 14.],
        s.steps(12, 8, 6),
    );
    s.block(OAK, [-88., 0., 17., 3.], y - 0.8, y);
    for x in [-84., -92.] {
        s.block(OAK, [x, 0., 0.7, 2.6], 0., y - 0.8);
    }
}

fn ramparts(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (a, b) in [(-79., 18.), (24., 50.), (56., 79.)] {
            let mid = 0.5 * (a + b);
            let y = level(mid);
            let w = 2. * half_wide(mid);
            for side in [-1., 1.] {
                s.block(STONE, [mid, side * 0.5 * w, b - a, 2.6], y - 3., y + 3.6);
            }
            s.block(STONE, [b, 0., 2.6, w], y - 3., y + 4.4);
            s.block(TURF, [mid, 0., b - a - 3., w - 3.], y, y + 1.6);
        }
        for x in [18., 50., 79.] {
            let y = level(x - 1.);
            for side in [-1., 1.] {
                let p = Vec2::new(x, side * half_wide(x));
                s.post(
                    WALL,
                    p,
                    &[(0.3, y - 1.), (1.2, y + 1.6), (1.2, y + 4.6)],
                    s.steps(10, 7, 5),
                );
                s.steep(SLATE, p, [1.4, y + 4.6, y + 6.6], s.steps(10, 7, 5));
            }
        }
    });
    s.block(STONE, [-46., 0., 34., 9.], HIGH, HIGH + 6.);
    s.gabled(SLATE, [-46., 0., 34.6, 9.6], [HIGH + 6., HIGH + 10.]);
}

/// The mouths of the galleries, cut for fifty guns.
fn guns(s: &mut Site) {
    for side in [-1., 1.] {
        for i in 0..12 {
            let x = -68. + 11.4 * i as f32;
            let top = level(x);
            let lean = 0.55 * (3.4 + 1.2 * (x * 0.21).sin());
            let z = side * (half_wide(x) + lean + 0.35);
            let at = Vec3::new(x, 0.46 * top, z);
            s.block(
                STONE,
                [x, z - side * 1.4, 4.4, 3.],
                0.46 * top - 0.8,
                0.46 * top + 3.4,
            );
            s.light(
                DARK,
                at + Vec3::Z * side * 0.12,
                Vec2::new(0., side),
                [2.6, 2.4],
                true,
            );
        }
    }
}

/// The castle bridge of 1735: one great arch, and four small ones under the road.
fn bridge(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [-90., 0., 22., 8.], HIGH - 5., HIGH);
        for x in [-98.5, -82.] {
            s.block(WALL, [x, 0., 5., 8.], 0., HIGH - 5.);
        }
        for side in [-1., 1.] {
            s.block(WALL, [-90., side * 3.8, 22., 0.5], HIGH, HIGH + 1.1);
            for k in 0..4 {
                let at = Vec3::new(-97. + 4.7 * k as f32, HIGH - 4.2, side * 4.);
                s.light(DARK, at, Vec2::new(0., side), [2.4, 3.], false);
            }
        }
    });
}

/// What is left on top: a broken gate tower, "the hollow tooth", and low walls.
fn ruins(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [40., 1., 6., 2.], level(40.) - 1., level(40.) + 11.);
        s.block(WALL, [36.4, 1., 1.6, 4.], level(40.) - 1., level(40.) + 7.6);
        s.block(WALL, [43.6, 0., 1.4, 3.], level(40.) - 1., level(40.) + 5.);
        for [x, z, l, w] in [
            [-52., -4., 15., 1.2],
            [-59., 0., 1.2, 8.],
            [-45., 1., 1.2, 9.],
            [-52., 5., 8., 1.2],
            [-24., 0., 9., 1.1],
            [-20., 3., 1.1, 6.],
        ] {
            s.block(STONE, [x, z, l, w], HIGH, HIGH + 1.5);
        }
        for (a, b) in [(-79., 18.), (24., 50.), (56., 79.)] {
            let mid = 0.5 * (a + b);
            for side in [-1., 1.] {
                s.block(
                    STONE,
                    [mid, side * (half_wide(mid) - 0.3), b - a, 0.7],
                    level(mid),
                    level(mid) + 1.1,
                );
            }
        }
    });
}
