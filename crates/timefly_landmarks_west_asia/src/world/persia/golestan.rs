//! The Edifice of the Sun in the Golestan Palace, 1867: a shah saw pictures of tall European
//! houses and wanted one to look at Tehran from. Five floors, two towers, a clock from Queen
//! Victoria, and yellow and pink tiles over every bit of it.
//!
//! `+z` looks west, over the garden and its pools.
use super::*;

const FACE: f32 = -8.;
const LONG: f32 = 68.;
const ROSE: Colour = [206, 128, 126];
const YELLOW: Colour = [222, 178, 82];
const GLAZE: Colour = [84, 120, 158];

pub(super) fn palace(s: &mut Site) {
    s.block(FLAGS, [0., 0., 84., 58.], 0., LOW);
    let back = FACE - 9.6;
    let wing = |s: &mut Site, x: f32, l: f32, w: f32, top: f32| {
        s.block(CREAM, [x, FACE - 0.5 * w, l, w], 0., top);
    };
    s.with_finish(Finish::Stone, |s| {
        s.block(CREAM, [0., FACE + 0.3, LONG, 0.6], 0., LOW + 1.4);
    });
    wing(s, 0., LONG, 19., 12.);
    wing(s, 0., 30., 19., 19.5);
    tiles(s);
    for side in [-1., 1.] {
        tower(s, Vec2::new(side * 9.6, FACE - 3.9));
        // Small pointed roofs over the ends of the wings.
        s.block(ROSE, [side * 30., FACE - 3., 7., 6.], 12., 14.4);
        s.taper(
            GLAZE,
            [side * 30., FACE - 3., 7.8, 6.8],
            14.4,
            17.,
            [2.4, 1.6],
        );
    }
    // The clock, between the towers.
    s.block(YELLOW, [0., FACE - 3., 4.6, 4.6], 19.5, 26.4);
    s.taper(GLAZE, [0., FACE - 3., 5.4, 5.4], 26.4, 29.4, [0.4, 0.4]);
    let dial: Vec<_> = (0..12)
        .map(|i| {
            point(Vec2::ZERO, 0.)
                + Vec3::new(
                    1.4 * radial(i, 12).x,
                    24. + 1.4 * radial(i, 12).y,
                    FACE - 0.66,
                )
        })
        .collect();
    face(s.m.part(CREAM), &dial, Vec3::Z);
    s.block(NIGHT, [0.3, FACE - 0.62, 0.8, 0.06], 23.94, 24.06);
    s.block(NIGHT, [0., FACE - 0.62, 0.12, 0.06], 24., 25.1);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(
            WORN,
            [0., back, LONG + 0.6, 19.6],
            12.,
            13.4,
            [LONG - 8., 9.],
        );
    });
    garden(s);
}

/// The tiled front: a loggia with mirrors in the middle, windows in two rows on the wings.
fn tiles(s: &mut Site) {
    let v = |x: f32| Vec2::new(x, FACE);
    for side in [-1., 1.] {
        let (a, b) = (v(side * 15.4), v(side * 33.8));
        for (lo, high) in [(LOW + 1.5, 4.), (7., 3.8)] {
            s.blind(GLAZE, [a, b], Vec2::Y, 5, [lo, 3., high]);
            let off = Vec2::Y * 0.07;
            s.blind(NIGHT, [a + off, b + off], Vec2::Y, 5, [lo, 2.1, high - 0.5]);
        }
    }
    if !s.near() {
        return;
    }
    for (y, c) in [(6.2, YELLOW), (11.4, ROSE)] {
        s.block(c, [0., FACE + 0.05, LONG, 0.24], y, y + 0.5);
    }
    // Between the windows, tall panels of flowers.
    for i in 0..12 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = side * (15.4 + 3.68 * (i / 2) as f32);
        for (lo, c) in [(LOW + 1.7, ROSE), (7.2, YELLOW)] {
            s.block(c, [x, FACE + 0.04, 0.46, 0.16], lo, lo + 3.4);
        }
    }
    // The balcony of the shah.
    s.block(GLAZE, [0., FACE + 0.06, 13., 0.16], LOW + 1.5, 19.2);
    let mid = v(0.) + Vec2::Y * 0.14;
    s.panel(NIGHT, mid, Vec2::Y, [8.4, 8.2], 8.);
    s.panel(NIGHT, mid, Vec2::Y, [4., 5.2], LOW + 1.5);
    for x in [-2.8, 2.8] {
        s.post(
            CREAM,
            Vec2::new(x, FACE + 0.7),
            &[(0.34, 7.4), (0.28, 13.6)],
            s.steps(10, 6, 4),
        );
    }
    s.block(CREAM, [0., FACE + 0.7, 10., 1.6], 6.9, 7.4);
    s.block(YELLOW, [0., FACE + 0.12, 13., 0.3], 17.4, 18.2);
}

/// A tower of open floors, each stepping in, with a pointed roof.
fn tower(s: &mut Site, p: Vec2) {
    s.block(YELLOW, [p.x, p.y, 7.2, 7.2], 19., 21.);
    let mut y = 21.;
    for (i, half) in [3.3, 2.9].into_iter().enumerate() {
        let high = 4.4;
        s.block(ROSE, [p.x, p.y, 1.2 * half, 1.2 * half], y, y + high);
        for u in [-1., 1.] {
            for w in [-1., 1.] {
                let q = p + Vec2::new(u, w) * (half - 0.4);
                s.block(YELLOW, [q.x, q.y, 0.8, 0.8], y, y + high);
            }
        }
        if s.near() {
            for (k, out) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .into_iter()
                .enumerate()
            {
                let q = p + out * (half - 0.4);
                let size = [2. * half - 1.6, y + 3.4, y + high];
                s.placed(q, facing(out) + 0. * k as f32, |s| {
                    s.bay(YELLOW, Vec2::ZERO, y, size, [0.3, 0.5], true);
                });
            }
        }
        y += high;
        let c = if i == 0 { GLAZE } else { ROSE };
        s.block(c, [p.x, p.y, 2. * half + 0.8, 2. * half + 0.8], y, y + 0.6);
        y += 0.6;
    }
    s.taper(GLAZE, [p.x, p.y, 6., 6.], y, 34.4, [0.3, 0.3]);
    s.post(YELLOW, p, &[(0.16, 34.3), (0.03, 35.)], 5);
}

/// Pools in a row, plane trees, roses.
fn garden(s: &mut Site) {
    s.block(CREAM, [0., 11., 60., 9.], 0., LOW + 0.3);
    s.block(WATER, [0., 11., 58., 7.6], 0., LOW + 0.36);
    for x in [-21., 0., 21.] {
        for z in [0.4, 22.] {
            s.block(GRASS, [x, z, 17., 7.], 0., LOW + 0.14);
            for i in 0..2 {
                let u = x + 8. * (i as f32 - 0.5);
                s.tree(
                    Vec2::new(u, z + 0.6),
                    LOW,
                    6. + 3. * spread((x as i32 + 40) as usize + i),
                );
            }
            if s.near() {
                for i in 0..5 {
                    let p = Vec2::new(x - 7. + 3.5 * i as f32, z + 2.8);
                    s.post(ROSE, p, &[(0.5, LOW + 0.1), (0.6, 1.), (0., 1.4)], 5);
                }
            }
        }
    }
}
