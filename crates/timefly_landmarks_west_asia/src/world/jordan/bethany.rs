//! The Baptism Site by the Jordan: a cross-shaped pool under a chapel on four piers, and the marble
//! stair down to it from a basilica. `+x` runs south-east, down the stair; the floor lies 3 m
//! under the plain. The shapes below are measured from the pool's middle.
use super::*;

const LIME: Colour = [214, 200, 170];
const WORN_LIME: Colour = [188, 172, 140];
const BLACK_MARBLE: Colour = [84, 82, 84];
const PLAIN: f32 = 3.;
/// Where the piers stand, seen from the pool's middle.
const PIERS: [(f32, f32); 4] = [(3.6, -3.6), (-3.6, -3.6), (3.6, 3.6), (-3.6, 3.6)];
/// The basilica at the head of the stair.
const BASILICA: [f32; 4] = [-46., 0., 19., 16.];

/// The pool lies toward the south-east end, so that the basilica fits in the middle of the plan.
pub(super) fn pool(s: &mut Site) {
    s.placed(Vec2::new(24., 0.), 0., laid);
}

fn laid(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        // The plain the basilica stands on, and the pit's floor of silt.
        s.taper(EARTH, [-45.5, 0., 35., 32.], 0., PLAIN, [31., 28.]);
        match s.phase {
            Some("chapel") => {
                stair(s, LIME);
                basin(s, LIME, true);
                chapel(s);
                church(s);
            }
            Some("silt") => {
                basin(s, WORN_LIME, false);
                stumps(s, 1.5);
                s.rooms_broken_on(WORN_LIME, BASILICA, 0.8, PLAIN, 1.2);
                s.strewn(WORN_LIME, [-14., 0., 34., 20.], 0., s.steps(60, 26, 8), 1.1);
            }
            _ => {
                stair(s, WORN_LIME);
                basin(s, WORN_LIME, true);
                stumps(s, 1.2);
                let [x, z, l, w] = BASILICA;
                s.block(PATCH, [x, z, l - 1., w - 1.], PLAIN, PLAIN + 0.14);
                s.rooms_broken_on(WORN_LIME, BASILICA, 0.8, PLAIN, 0.8);
                for i in 0..8 {
                    let side = if i % 2 == 0 { -3.6 } else { 3.6 };
                    let p = Vec2::new(x - 6. + 4. * (i / 2) as f32, side);
                    let hi = PLAIN + 0.7 + 1.1 * spread(i * 3 + 4);
                    s.post(PATCH, p, &[(0.34, PLAIN), (0.3, hi)], s.steps(10, 6, 4));
                }
                shelter(s);
            }
        }
    });
    let old = s.phase == Some("chapel");
    let n = s.steps(26, 12, 5);
    for i in 0..n {
        let (a, b) = (spread(i * 3 + 1), spread(i * 7 + 5));
        let p = Vec2::new(-24. + 38. * a, if i % 2 == 0 { -13. } else { 13. } + 3. * b);
        // Tamarisks and reeds.
        s.roundel(
            [122, 134, 92],
            p.into(),
            &[(0.8, 0.), (1.4, 1.1), (0.5, 2.4), (0., 2.9)],
        );
    }
    if old {
        palm(s, Vec2::new(12., -11.), 0., 7.);
        palm(s, Vec2::new(14., 9.), 0., 6.);
    }
}

fn stair(s: &mut Site, c: Colour) {
    let (from, to) = (-29., -7.);
    let n = 22;
    for i in 0..n {
        let x = from + (to - from) * (i as f32 + 0.5) / n as f32;
        let hi = PLAIN - (PLAIN - 0.62) * i as f32 / (n - 1) as f32;
        let tone = if i % 2 == 0 {
            BLACK_MARBLE
        } else {
            [100, 98, 98]
        };
        s.block(tone, [x, 0., 1., 4.4], 0., hi);
    }
    for side in [-1., 1.] {
        s.block(c, [-18., side * 2.7, 23., 1.], 0., PLAIN + 0.7);
    }
}

/// The pool, its corners filled by the piers' feet, so that the water makes a cross.
fn basin(s: &mut Site, c: Colour, water: bool) {
    s.ring(c, Vec2::ZERO, [6.8, 7.8], 0., 0.9);
    let floor = if water { WATER } else { EARTH };
    s.turn(floor, [0., 0.], &[(6.9, 0.), (6.9, 0.62)]);
    for (x, z) in PIERS {
        s.block(c, [x, z, 3., 3.], 0., 0.95);
    }
}

fn chapel(s: &mut Site) {
    for (x, z) in PIERS {
        s.block(LIME, [x, z, 1.7, 1.7], 0.95, 5.);
    }
    let bay = [5.5, 4.6, 5.6];
    for side in [-1., 1.] {
        s.bay(
            LIME,
            Vec2::new(0., side * 3.6),
            0.95,
            bay,
            [1.7, 0.9],
            false,
        );
        s.placed(Vec2::new(side * 3.6, 0.), 0.5 * PI, |s| {
            s.bay(LIME, Vec2::ZERO, 0.95, bay, [1.7, 0.9], false);
        });
    }
    s.block(LIME, [0., 0., 9.2, 9.2], 5.6, 6.1);
    s.room(LIME, [0., 0., 8.8, 8.8], 0.7, [6.1, 9.4], [NONE; 4]);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.lights(DARK, point(out * 4.4, 7.), out, [2., 3.4], [0.8, 1.5]);
    }
    s.taper(CLAY_TILE, [0., 0., 9.6, 9.6], 9.4, 12., [0.3, 0.3]);
}

fn church(s: &mut Site) {
    let [x, z, l, w] = BASILICA;
    let y = PLAIN;
    s.block(PATCH, [x, z, l - 1., w - 1.], y, y + 0.14);
    s.room(
        LIME,
        BASILICA,
        0.8,
        [y, y + 5.],
        [NONE, [2.2, 3.4], NONE, NONE],
    );
    let n = s.steps(12, 8, 5);
    for side in [-1., 1.] {
        for i in 0..5 {
            let p = Vec2::new(x - 7. + 3.5 * i as f32, z + side * 3.6);
            s.post(
                MARBLE,
                p,
                &[(0.42, y), (0.32, y + 0.4), (0.3, y + 3.9), (0.5, y + 4.4)],
                n,
            );
        }
        s.block(LIME, [x, z + side * 3.6, l, 0.7], y + 4.4, y + 7.4);
        s.block(
            CLAY_TILE,
            [x, z + side * 5.9, l + 0.4, 4.6],
            y + 5.,
            y + 5.4,
        );
        s.block(
            LIME,
            [x + side * 0.5 * (l - 0.7), z, 0.7, 6.5],
            y + 5.,
            y + 7.4,
        );
        let at = Vec3::new(x, y + 5.7, z + side * 3.95);
        s.lights(DARK, at, Vec2::Y * side, [4., 4.2], [0.8, 1.3]);
    }
    pitched(s, CLAY_TILE, [x - 9.8, x + 9.8], z, 4.3, [y + 7.3, y + 9.4]);
}

/// The piers as they were found.
fn stumps(s: &mut Site, more: f32) {
    for (i, (x, z)) in PIERS.into_iter().enumerate() {
        let hi = 1.6 + more * spread(i * 5 + 3);
        s.block(WORN_LIME, [x, z, 1.7, 1.7], 0.95, hi);
    }
}

/// Light roofs on posts over the piers and over the church's floor.
fn shelter(s: &mut Site) {
    for (at, lo, hi) in [
        ([0., 0., 13., 13.], 0.6, 5.6),
        ([-46., 0., 21., 18.], PLAIN, 8.4),
    ] {
        let [x, z, l, w] = at;
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let p = Vec2::new(x + a * 0.46 * l, z + b * 0.46 * w);
            s.beam(TIMBER, point(p, lo), point(p, hi), 0.14);
        }
        for side in [-1., 1.] {
            let v = z + side * 0.46 * w;
            s.beam(
                TIMBER,
                Vec3::new(x - 0.5 * l, hi, v),
                Vec3::new(x + 0.5 * l, hi, v),
                0.12,
            );
        }
        s.block([198, 176, 132], at, hi + 0.12, hi + 0.36);
    }
}

impl Site<'_> {
    /// Like [`Site::rooms_broken`], standing at `lo`.
    fn rooms_broken_on(&mut self, c: Colour, [x, z, l, w]: [f32; 4], t: f32, lo: f32, mean: f32) {
        for side in [-0.5, 0.5] {
            self.broken(c, [x, z + side * (w - t), l, t], lo, mean);
            self.broken(c, [x + side * (l - t), z, t, w - 2. * t], lo, mean);
        }
    }
}
