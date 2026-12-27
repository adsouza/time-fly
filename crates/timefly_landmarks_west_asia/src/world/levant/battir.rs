//! Battir's Roman pool and the terraces above it. `+x` runs uphill, south of east.
use super::*;

const NONE: [f32; 2] = [0., 0.];

const STONE: Colour = [196, 182, 152];
const OLD_STONE: Colour = [168, 154, 126];
const SOIL: Colour = [142, 108, 76];
const VINE: Colour = [104, 134, 62];
const OLIVE: Colour = [122, 134, 98];
/// The pool, as mapped: 13 by 14 m.
const POOL: [f32; 4] = [-7., 0., 13., 13.8];
const STEP: f32 = 2.3;
const RISES: usize = 7;

/// Where terrace `k`'s wall runs at `z`, following the hill's curve.
fn wall(k: usize, z: f32) -> f32 {
    let k = k as f32;
    6. + 5.1 * k + 1.5 * (0.075 * z + 0.6 * k).sin() + 0.0022 * z * z
}

pub(super) fn terraces(s: &mut Site) {
    let now = s.phase == Some("village");
    s.with_finish(Finish::Stone, |s| {
        hill(s);
        basin(s, now);
        spring(s, now);
        if now {
            for (i, (x, z, w)) in [
                (35.5, -21., 8.),
                (35.5, -8., 9.),
                (35.5, 9., 8.),
                (35.5, 22., 7.),
            ]
            .into_iter()
            .enumerate()
            {
                let lo = STEP * RISES as f32 - 5.;
                let hi = STEP * RISES as f32 + 3.6 + 0.9 * (i % 2) as f32;
                s.block(STONE, [x + 6.5, z, 7., w], lo, hi);
                s.block(ROOF, [x + 6.5, z, 6.2, w - 0.8], hi, hi + 0.14);
                let at = Vec3::new(x + 3., hi - 2.5, z);
                s.lights(DARK, at, Vec2::NEG_X, [2., 3.], [1., 1.6]);
            }
        }
    });
    for k in 0..RISES {
        planted(s, k);
    }
}

fn hill(s: &mut Site) {
    let n = s.steps(26, 13, 6);
    for k in 0..RISES {
        // Each is a little shorter than the one below it, so no two ends lie in one plane.
        let long = 60. - 0.4 * k as f32;
        let z = |i: usize| long * (i as f32 / n as f32 - 0.5);
        let (lo, hi) = (STEP * k as f32, STEP * (k + 1) as f32);
        let line = |inset: f32| -> Vec<Vec2> {
            let front = (0..=n).map(|i| Vec2::new(wall(k, z(i)) + inset, z(i)));
            front
                .chain([Vec2::new(47., 0.5 * long), Vec2::new(47., -0.5 * long)])
                .collect()
        };
        let c = if k % 2 == 0 { STONE } else { OLD_STONE };
        prism(s.m.part(c), &line(0.), lo, hi, true);
        prism(s.m.part(SOIL), &line(0.7), hi, hi + 0.05, true);
        for i in 0..n {
            let (a, b) = (wall(k, z(i)), wall(k, z(i + 1)));
            let x = 0.5 * (a + b);
            let size = Vec3::new(47. - x, STEP, long / n as f32);
            let mid = Vec3::new(0.5 * (x + 47.), 0.5 * (lo + hi), 0.5 * (z(i) + z(i + 1)));
            s.m.collide(mid, size);
        }
        // Stones stepped out of the wall make the way up.
        if s.full() {
            for j in 0..5 {
                let v = -20. + 9. * (k % 5) as f32 + 0.7 * j as f32;
                let y = lo + STEP * (j as f32 + 0.4) / 5.;
                s.block(OLD_STONE, [wall(k, v) - 0.2, v, 0.8, 0.6], y, y + 0.2);
            }
        }
    }
}

fn basin(s: &mut Site, now: bool) {
    let [x, z, l, w] = POOL;
    s.room(STONE, [x, z, l + 2., w + 2.], 1., [0., 1.5], [NONE; 4]);
    s.block(WATER, [x, z, l, w], 0., 0.75);
    s.climb(
        STONE,
        Vec3::new(-12.9, 0.7, 5.4),
        Vec3::new(-10.5, 1.4, 5.4),
        1.4,
        0.5,
    );
    // Channels run from it to the plots below, each closed by a stone at its head.
    for (v, c) in [(-3., STONE), (3.5, OLD_STONE)] {
        for side in [-0.45, 0.45] {
            s.block(c, [-22., v + side, 14., 0.3], 0., 0.8);
        }
        s.block(WATER, [-22., v, 14., 0.6], 0., 0.64);
    }
    for i in 0..s.steps(9, 5, 3) {
        let u = -17.5 - 1.5 * i as f32;
        for (v, long) in [(-9., 9.), (12., 13.)] {
            s.block(VINE, [u, v, 0.55, long], 0., 0.62 + 0.3 * spread(i + 3));
        }
    }
    if now {
        for side in [-1., 1.] {
            let v = z + side * (0.5 * w + 0.9);
            s.beam(DARK, Vec3::new(-14., 2.4, v), Vec3::new(0., 2.4, v), 0.04);
            for i in 0..6 {
                let p = Vec2::new(-14. + 2.8 * i as f32, v);
                s.beam(DARK, point(p, 1.4), point(p, 2.4), 0.04);
            }
        }
    }
}

/// The spring comes out of the rock under an arch in the lowest wall.
fn spring(s: &mut Site, now: bool) {
    let x = wall(0, 0.);
    let c = if now { STONE } else { OLD_STONE };
    s.block(c, [x + 0.2, 0., 1.6, 5.], 0., STEP + 0.9);
    let at = Vec3::new(x - 0.6, 0., 0.);
    s.lights(DARK, at, Vec2::NEG_X, [1., 1.], [2., 2.3]);
    for side in [-0.5, 0.5] {
        s.block(c, [2.8, side, 4.8, 0.3], 0., 1.2);
    }
    s.block(WATER, [2.8, 0., 4.8, 0.7], 0., 1.);
}

fn planted(s: &mut Site, k: usize) {
    let y = STEP * (k + 1) as f32;
    let n = s.steps(11, 7, 3);
    for i in 0..n {
        let z = 54. * ((i as f32 + 0.5) / n as f32 - 0.5);
        let x = wall(k, z) + 2.7;
        if k + 1 == RISES && i % 2 == 0 {
            continue;
        }
        if k % 3 == 1 {
            // Beds of vegetables, watered in turn by the eight families.
            s.block(VINE, [x, z, 2.2, 0.8 * 54. / n as f32], y, y + 0.4);
        } else {
            let h = 2.6 + 0.9 * spread(i * 3 + k * 11);
            let p = Vec2::new(x, z);
            s.post(
                TIMBER,
                p,
                &[(0.22, y), (0.16, y + 0.45 * h)],
                s.steps(5, 4, 3),
            );
            let r = 0.42 * h;
            let crown = [
                (0.4 * r, y + 0.35 * h),
                (r, y + 0.6 * h),
                (0.6 * r, y + 0.9 * h),
                (0., y + h),
            ];
            s.post(OLIVE, p, &crown, s.steps(7, 5, 4));
        }
    }
}
