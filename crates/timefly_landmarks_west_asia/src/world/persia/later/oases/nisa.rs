//! Old Nisa, the first home of the Parthian kings: a fort of mud brick below the mountains, with a
//! round hall 17 m across under one dome, a square hall held up by four thick pillars, and
//! storerooms full of jars whose labels are still read today.
//!
//! The heart of the fort, in the places where its walls were found.
use super::*;

const ROUND: [f32; 4] = [-36.6, -21.9, 30., 30.];
const SQUARE: [f32; 4] = [36.2, 42.2, 38., 34.];
const TOWER: [f32; 4] = [-15., 14.3, 60., 60.];
const RED_HOUSE: [f32; 4] = [-0.4, -42.4, 40., 36.];
const RED_WASH: Colour = [150, 62, 48];

pub(super) fn halls(s: &mut Site) {
    s.block(LOESS, [0., 0., 116., 124.], 0., LOW);
    match s.phase {
        Some("kings") => s.with_finish(Finish::Plaster, kings),
        Some("fallen") => ruins(s, ADOBE, [1., 5.4], false),
        _ => ruins(s, ADOBE, [1.6, 3.2], true),
    }
}

fn kings(s: &mut Site) {
    // The round hall: a thick square of brick with a dome that starts low.
    let p = Vec2::new(ROUND[0], ROUND[1]);
    s.block(PLASTER, ROUND, 0., 9.);
    s.block(RED_WASH, [p.x, p.y, 30.3, 30.3], 0., LOW + 1.);
    s.onion(PLASTER, p, 9., [10.6, 9.5], 0.);
    // The square hall, and its porch with eight ways in.
    let [x, z, l, w] = SQUARE;
    s.block(PLASTER, SQUARE, 0., 11.);
    s.teeth(PLASTER, SQUARE, 11., 2.6);
    s.block(PLASTER, [x, z, 20., 20.], 11., 13.4);
    let front = [x - 0.44 * l, x + 0.44 * l].map(|x| Vec2::new(x, z + 0.5 * w));
    s.blind(NIGHT, front, Vec2::Y, 8, [LOW, 2.6, 5.4]);
    s.block(RED_WASH, [x, z, l + 0.3, w + 0.3], 0., LOW + 0.9);
    // The tower: a high block with two rings of dark passages round its foot.
    let [x, z, l, w] = TOWER;
    for (share, y) in [(1., 6.), (0.66, 9.), (0.36, 19.)] {
        let at = [x, z, share * l, share * w];
        s.block(PLASTER, at, 0., y);
        s.teeth(PLASTER, at, y, 2.8);
    }
    // The red house, with four pillars in its porch.
    let [x, z, l, w] = RED_HOUSE;
    let hall = [x, z - 3., l, w - 6.];
    s.block(RED_WASH, hall, 0., 7.6);
    s.block(PLASTER, [x, z, l + 0.6, w], 7.6, 8.8);
    s.teeth(PLASTER, [x, z, l + 0.6, w], 8.8, 2.4);
    s.block(FLAGS, [x, z + 0.5 * w - 3., l, 6.], 0., LOW + 0.5);
    for i in 0..4 {
        let q = Vec2::new(x + 7.4 * (i as f32 - 1.5), z + 0.5 * w - 1.4);
        s.post(
            CREAM,
            q,
            &[(0.8, LOW + 0.5), (0.62, 7.6)],
            s.steps(10, 6, 5),
        );
    }
    for side in [-1., 1.] {
        s.block(
            RED_WASH,
            [x + side * 0.46 * l, z + 0.5 * w - 3., 3., 6.],
            0.,
            7.6,
        );
    }
    // The walls between them, and the plaza's trees.
    for at in [
        [24., -52., 9., 1.4],
        [38., -4., 1.4, 58.],
        [-53., 4., 1.4, 22.],
        [2., 58., 50., 1.4],
    ] {
        s.block(ADOBE, at, 0., 5.);
    }
    for i in 0..5 {
        s.tree(
            Vec2::new(26. + 2. * spread(i), -40. + 13. * i as f32),
            LOW,
            6.5,
        );
    }
}

/// What is in the ground: walls of rooms, higher where they were thicker.
fn ruins(s: &mut Site, c: Colour, high: [f32; 2], dug: bool) {
    if dug {
        // The floors, swept, a little darker than the hill.
        for at in [ROUND, SQUARE, TOWER, RED_HOUSE] {
            s.block(
                EARTH,
                [at[0], at[1], at[2] - 2., at[3] - 2.],
                0.,
                LOW + 0.05,
            );
        }
    }
    let p = Vec2::new(ROUND[0], ROUND[1]);
    worn_room(s, c, ROUND, 2.6, high, 3);
    let n = s.steps(18, 12, 8);
    for i in 0..n {
        let q = p + radial(i, n) * 9.6;
        let h = high[0] + (high[1] - high[0]) * spread(i * 5);
        s.placed(q, facing(radial(i, n)), |s| {
            let wide = 62. / n as f32;
            s.taper(c, [0., 0., wide, 2.2], 0., h, [0.96 * wide, 1.8]);
        });
    }
    worn_room(s, c, SQUARE, 4., high, 17);
    worn_room(s, c, [SQUARE[0], SQUARE[1], 23., 23.], 2., high, 23);
    for (x, z) in [(-3.5, -3.5), (3.5, -3.5), (-3.5, 3.5), (3.5, 3.5)] {
        s.block(
            c,
            [SQUARE[0] + x, SQUARE[1] + z, 2.4, 2.4],
            0.,
            0.8 * high[1],
        );
    }
    let [x, z, ..] = TOWER;
    worn_room(s, c, TOWER, 2.4, high, 31);
    worn_room(s, c, [x, z, 40., 40.], 2.2, high, 37);
    let core = high[1] + if dug { 3.4 } else { 6. };
    s.taper(c, [x, z, 22., 22.], 0., 0.6 * core, [18., 18.]);
    s.taper(c, [x, z, 16., 16.], 0.6 * core, core, [10., 9.]);
    worn_room(s, if dug { RED_WASH } else { c }, RED_HOUSE, 2., high, 41);
    for (i, x) in [-9., 9.].into_iter().enumerate() {
        stub(
            s,
            c,
            [RED_HOUSE[0] + x, RED_HOUSE[1], 1.6, 28.],
            high,
            47 + i,
        );
    }
    stub(s, c, [38., -4., 1.8, 58.], [0.8, 2.], 53);
}
