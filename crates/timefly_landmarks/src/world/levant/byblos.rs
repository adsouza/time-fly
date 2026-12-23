//! Byblos: the Crusaders' castle, built from Roman stones, and the far older Temple of the
//! Obelisks below it.
use super::*;

const SAND: Colour = [204, 178, 134];
const SAND_WORN: Colour = [178, 154, 116];
const GRANITE: Colour = [150, 142, 138];

/// `x` runs east and `z` south.
pub(super) fn castle(s: &mut Site) {
    let whole = s.phase == Some("castle");
    let c = if whole { SAND } else { SAND_WORN };
    // The rock it stands on, cut by a ditch.
    s.taper(RUBBLE, [0., 0., 62., 60.], 0., 2.4, [58., 56.]);
    let lo = 2.4;
    s.with_finish(Finish::Stone, |s| {
        let h = lo + 11.;
        for side in [-1., 1.] {
            let north = [0., side * 21.6, 34., 2.8];
            let west = [side * 23., 0., 2.8, 32.];
            if whole {
                if side < 0. {
                    // The gate is on the north, beside the middle tower.
                    s.block(c, [-11.2, north[1], 11.6, 2.8], lo, h);
                    s.block(c, [8.8, north[1], 16.4, 2.8], lo, h);
                    s.block(c, [-2.4, north[1], 6., 2.8], lo + 5., h);
                } else {
                    s.block(c, north, lo, h);
                }
                s.block(c, west, lo, h);
                s.teeth(c, [0., 0., 48.8, 46.], h, 2.6);
            } else {
                for part in [-1., 1.] {
                    let at = [part * 10.4, north[1], 14., 2.8];
                    s.broken(c, at, lo, if side < 0. { 8. } else { 6. });
                }
                s.broken(c, west, lo, if side < 0. { 9. } else { 6.4 });
            }
        }
        for (i, (x, z)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .into_iter()
            .enumerate()
        {
            let at = [x * 22., z * 21., 11., 11.];
            let h = if whole {
                lo + 15.
            } else {
                lo + [12., 9., 5., 11.][i]
            };
            s.block(c, at, lo, h);
            if whole {
                s.teeth(c, at, h, 2.4);
            } else {
                s.broken(c, at, h, 1.2);
            }
            columns(s, at, [x, z], lo);
        }
        // One more tower in the middle of the north side.
        s.block(
            c,
            [7., -24., 9., 8.],
            lo,
            if whole { h + 3. } else { lo + 9. },
        );
        keep(s, c, lo, whole);
        // The bridge over the ditch.
        s.climb(
            RUBBLE,
            Vec3::new(-2.4, 0., -30.),
            Vec3::new(-2.4, lo, -23.),
            4.,
            0.,
        );
    });
}

/// Shafts of Roman granite columns laid through the wall, showing as rows of round ends.
fn columns(s: &mut Site, [x, z, l, w]: [f32; 4], [dx, dz]: [f32; 2], lo: f32) {
    if !s.full() {
        return;
    }
    for y in [2., 5.] {
        for u in [-3.4, -1.1, 1.2, 3.5] {
            let a = Vec3::new(x + u, lo + y, z + dz * 0.5 * w);
            s.rod(GRANITE, a, a + Vec3::Z * dz * 0.16, 0.38);
            let b = Vec3::new(x + dx * 0.5 * l, lo + y, z + u);
            s.rod(GRANITE, b, b + Vec3::X * dx * 0.16, 0.38);
        }
    }
}

/// The keep: 21.3 by 17.6 m, with a door above the reach of ladders.
fn keep(s: &mut Site, c: Colour, lo: f32, whole: bool) {
    let at = [1., 1., 21.3, 17.6];
    let h = lo + 19.;
    let none = [0., 0.];
    s.room(c, at, 3.6, [lo, h], [none, none, none, [1.8, 3.4]]);
    s.block(c, [1., 1., 14.2, 10.6], lo + 8.4, lo + 9.4);
    s.block(c, [1., 1., 14.2, 10.6], h - 1.4, h - 0.4);
    if whole {
        s.teeth(c, at, h, 2.6);
        s.post(
            TIMBER,
            Vec2::new(1., 1.),
            &[(0.12, h - 0.4), (0.08, h + 8.)],
            5,
        );
        s.block([176, 48, 42], [2.8, 1., 3.4, 0.08], h + 5.6, h + 7.8);
    } else {
        s.broken(c, [1., -6., 21.3, 3.6], h, 0.8);
    }
    if s.near() {
        for side in [-1., 1.] {
            for x in [-4.4, 1., 6.4] {
                for y in [7., 14.] {
                    let z = 1. + side * 8.83;
                    s.block(DARK, [x, z, 0.4, 0.06], lo + y, lo + y + 2.2);
                }
            }
            // Bigger blocks at the corners.
            for z in [-1., 1.] {
                for k in 0..s.steps(9, 3, 0) {
                    let y = lo + 2.1 * k as f32;
                    let size = if k % 2 == 0 { [2.6, 1.6] } else { [1.6, 2.6] };
                    let p = [
                        1. + side * (10.7 - 0.5 * size[0]),
                        1. + z * (8.85 - 0.5 * size[1]),
                    ];
                    s.block(PATCH, [p[0], p[1], size[0], size[1]], y, y + 1.);
                }
            }
        }
    }
}

/// A walled yard full of standing stones round a small raised house. `+x` runs a little east of
/// south.
pub(super) fn obelisks(s: &mut Site) {
    let whole = s.phase == Some("shrine");
    let c = if whole { SAND } else { SAND_WORN };
    s.block(EARTH, [0., 0., 23., 22.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        let wall = |s: &mut Site, at: [f32; 4], h: f32| {
            if whole {
                s.block(c, at, 0.6, 0.6 + h);
            } else {
                s.broken(c, at, 0.6, 0.42 * h);
            }
        };
        for side in [-1., 1.] {
            wall(s, [side * 11., 0., 1., 22.], 2.6);
            wall(s, [side * 6.4, 10.5, 8.2, 1.], 2.6);
            wall(s, [0., -10.5, 21., 1.], 2.6);
        }
        // The raised house, with a porch and a square stone in its inner room.
        s.block(c, [0., -1., 12.4, 10.], 0.6, 1.7);
        for side in [-1., 1.] {
            let at = [side * 5.2, -1.4, 1., 8.4];
            wall(s, at, if whole { 5. } else { 3.4 });
            wall(s, [side * 3.4, 2.5, 3.4, 1.], if whole { 5. } else { 3. });
        }
        wall(s, [0., -5.4, 11.4, 1.], if whole { 5. } else { 3.4 });
        s.block(PATCH, [0., -2.2, 1.7, 1.7], 1.7, 2.7);
        s.taper(PATCH, [0., -2.2, 1., 1.], 2.7, 5., [0.6, 0.6]);
        s.climb(c, Vec3::new(0., 0.6, 6.), Vec3::new(0., 1.7, 4.), 3., 0.6);
        if whole {
            s.block(ROOF, [0., -1.4, 11.8, 8.8], 5.6, 6.1);
        }
        // About thirty obelisks, from knee high to twice a man's height.
        let mut n = 0;
        for i in 0..90 {
            let p = Vec2::new(
                19.6 * (spread(i * 5) - 0.5),
                18.6 * (spread(i * 7 + 3) - 0.5),
            );
            if p.x.abs() < 6.9 && (-6.8..6.6).contains(&p.y) || p.x.abs() < 1.9 && p.y > 0. {
                continue;
            }
            n += 1;
            if n > 30 {
                break;
            }
            let h = 0.7 + 2.8 * spread(i + 21).powi(2);
            let k = 0.3 + 0.12 * h;
            s.taper(
                PATCH,
                [p.x, p.y, k, k],
                0.6,
                0.6 + 0.86 * h,
                [0.72 * k, 0.72 * k],
            );
            s.taper(
                PATCH,
                [p.x, p.y, 0.72 * k, 0.72 * k],
                0.6 + 0.86 * h,
                0.6 + h,
                [0.05, 0.05],
            );
        }
    });
}
