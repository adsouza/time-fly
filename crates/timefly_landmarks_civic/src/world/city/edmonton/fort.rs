//! Edmonton House, the Hudson's Bay Company's post on the terrace under today's Legislature
//! grounds: a palisade of squared logs with a bastion at each corner, stores and quarters round
//! its yard and, until about 1873, the chief factor's great log house in the middle
//! (<https://en.wikipedia.org/wiki/Fort_Edmonton>,
//! <https://edmontonhistoricalboard.com/structures/big-house-fort-edmonton>).
//!
//! `+x` is north, up the hill, and `+z` east; the river is to the south. The Big House's 70 by 60
//! feet and three storeys are recorded. The palisade's size and the other buildings' places are
//! estimates: no source at hand gives them.
use super::*;

const LOG: Colour = [134, 112, 88];
const WEATHERED: Colour = [118, 104, 88];
const SHINGLE: Colour = [104, 92, 80];
const EARTH: Colour = [142, 124, 96];

/// Half the palisade, north to south and west to east.
const HALF: [f32; 2] = [32., 45.];
const TOP: f32 = 5.5;

pub(super) fn build(s: &mut Site) {
    s.block(EARTH, [0., 0., 2. * HALF[0], 2. * HALF[1]], 0., LOW);
    s.with_finish(Finish::Timber, |s| {
        palisade(s);
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            bastion(s, [x * HALF[0], z * HALF[1]]);
        }
        // Stores and the trading shop along the two sides, the men's quarters across the back.
        for z in [-35., 35.] {
            range(s, [14., z, 24., 8.], 5.);
            range(s, [-14., z, 24., 8.], 5.);
        }
        range(s, [25., -13., 7., 22.], 4.);
        range(s, [25., 13., 7., 22.], 4.);
        if s.phase != Some("late") {
            big_house(s);
        }
    });
    s.rod(LOG, Vec3::new(-20., 0., 0.), Vec3::new(-20., 17., 0.), 0.16);
    s.block(RED, [-20., 1.5, 0.08, 2.8], 15., 16.7);
    s.m.one_finish_a_colour();
}

/// Logs set side by side, sharp at the top, with a gallery behind and a gate to the river and to
/// the hill.
fn palisade(s: &mut Site) {
    let [a, b] = HALF;
    let gate = 2.4;
    for x in [-a, a] {
        for side in [-1., 1.] {
            pickets(s, Vec2::new(x, side * b), Vec2::new(x, side * gate));
            s.block(LOG, [x, side * (gate + 0.3), 0.6, 0.6], 0., TOP + 1.2);
        }
        s.block(LOG, [x, 0., 0.7, 2. * gate + 1.2], TOP - 0.7, TOP);
        s.block(
            WEATHERED,
            [x * 0.965, 0., 1.2, 2. * b - 4.],
            TOP - 1.9,
            TOP - 1.7,
        );
        for side in [-1., 1.] {
            // The gate's leaves, swung back into the yard.
            s.block(
                WEATHERED,
                [x - x.signum() * 1.4, side * gate, 2.4, 0.2],
                0.2,
                TOP - 1.9,
            );
        }
    }
    for z in [-b, b] {
        pickets(s, Vec2::new(-a, z), Vec2::new(a, z));
    }
}

fn pickets(s: &mut Site, a: Vec2, b: Vec2) {
    let length = a.distance(b);
    let n = s.steps((length / 0.45) as usize, (length / 1.8) as usize, 1);
    if n <= 1 {
        s.walling(LOG, [a, b], 0.35, [0., TOP]);
        return;
    }
    s.walling(LOG, [a, b], 0.26, [0., TOP - 0.9]);
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let w = length / n as f32 * 0.86;
        s.taper(LOG, [p.x, p.y, w, w.min(0.4)], TOP - 0.9, TOP, [0.05, 0.05]);
    }
}

/// A square tower of squared logs, its upper floor wider than the lower, with ports for the guns.
fn bastion(s: &mut Site, [x, z]: [f32; 2]) {
    s.block(LOG, [x, z, 5., 5.], 0., TOP);
    s.block(LOG, [x, z, 6., 6.], TOP, TOP + 2.9);
    s.taper(SHINGLE, [x, z, 6.8, 6.8], TOP + 2.9, TOP + 5.6, [0.2, 0.2]);
    if s.near() {
        for (dx, dz) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
            let size = [0.9_f32, 0.12];
            let [w, d] = if dx == 0. { size } else { [size[1], size[0]] };
            s.block(
                DARK,
                [x + 3.02 * dx, z + 3.02 * dz, w, d],
                TOP + 0.9,
                TOP + 1.8,
            );
        }
    }
}

/// A long low building of squared logs under a shingled roof, with a chimney.
fn range(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    s.placed(Vec2::new(x, z), 0., |s| {
        s.range([WEATHERED, SHINGLE], [0., 0., l, w], h, 2.6);
        courses(s, [l, w], [0.4, h - 0.2]);
        s.block(STONE, [l * 0.22, w * 0.12, 1.1, 1.1], h, h + 3.6);
    });
}

/// The shadow lines between logs.
fn courses(s: &mut Site, [l, w]: [f32; 2], [lo, hi]: [f32; 2]) {
    if !s.full() {
        return;
    }
    let n = ((hi - lo) / 0.9) as usize;
    for i in 1..=n {
        let y = lo + (hi - lo) * i as f32 / (n + 1) as f32;
        s.block(DARK, [0., 0., l + 0.05, w + 0.05], y, y + 0.05);
    }
}

/// The chief factor's house: 70 feet by 60, three storeys and a loft under a hipped roof, with a
/// gallery across the front and the back.
fn big_house(s: &mut Site) {
    let [l, w] = [21.3, 18.3];
    s.block(STONE, [0., 0., l + 0.4, w + 0.4], 0., 1.);
    s.block(LOG, [0., 0., l, w], 1., 10.4);
    courses(s, [l, w], [1.2, 10.2]);
    s.taper(SHINGLE, [0., 0., l + 1.4, w + 1.4], 10.4, 16., [7., 1.]);
    for z in [-4.5, 4.5] {
        s.block(STONE, [0., z, 1.4, 1.4], 12., 17.4);
    }
    for side in [-1., 1.] {
        let front = side * (l * 0.5 + 1.4);
        s.block(WEATHERED, [front, 0., 2.8, w], 3.9, 4.15);
        s.block(WEATHERED, [front, 0., 2.8, w], 0.7, 1.);
        let n = s.steps(7, 5, 2);
        for i in 0..n {
            let z = (w - 0.6) * (i as f32 / (n - 1) as f32 - 0.5);
            s.block(LOG, [side * (l * 0.5 + 2.6), z, 0.3, 0.3], 0., 5.1);
        }
    }
    if s.near() {
        for (across, reach, span) in [(false, l, w), (true, w, l)] {
            for side in [-1., 1.] {
                for i in 0..5 {
                    let along = span * (i as f32 + 0.5) / 5. - span * 0.5;
                    for y in [1.9, 4.9, 7.9] {
                        let out = side * (reach * 0.5 + 0.04);
                        let p = if across {
                            [along, out, 1.1, 0.12]
                        } else {
                            [out, along, 0.12, 1.1]
                        };
                        s.block(DARK, p, y, y + 1.5);
                    }
                }
            }
        }
    }
}
