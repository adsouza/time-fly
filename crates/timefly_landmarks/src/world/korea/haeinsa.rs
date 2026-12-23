//! The library of Haeinsa: more than eighty thousand printing blocks, every word the Buddha is
//! said to have said, in two long halls that are nothing but windows. `+z` looks down the hill, to
//! the south-west.
use super::*;

const SALT_EARTH: Colour = [196, 176, 142];
const BLOCKS: Colour = [74, 56, 46];
const LONG: f32 = 60.4;
const DEEP: f32 = 8.8;
const FLOOR: f32 = LOW + 0.9;
const TALL: f32 = 4.2;

pub(super) fn library(s: &mut Site) {
    s.block(SAND, [0., 0., 84., 66.], 0., LOW);
    for z in [-14.5, 10.5] {
        s.block(GRANITE, [0., z, LONG + 4., DEEP + 4.4], 0., FLOOR);
        stacks(s, z);
    }
    // Two small halls close the court at its ends.
    for side in [-1., 1.] {
        s.placed(Vec2::new(side * 28., -2.), side * 0.5 * PI, |s| {
            s.block(GRANITE, [0., 0., 9., 6.4], 0., LOW + 0.5);
            s.hall(PLAIN, [0., 0., 7., 4.4], LOW + 0.5, 2, [2.7, 2.2]);
        });
    }
    s.walled_yard([0., -2., 78., 50.], 2.6, 7.);
    // The way in, whose shadow makes a lotus on one day in spring and one in autumn.
    s.block(LIME, [0., 23., 8., 0.5], LOW + 3.2, LOW + 4.);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(TILE, [0., 23., 10., 4.6], LOW + 4., 1.9)
    });
    for x in [-3.6, 3.6] {
        s.block(PLAIN.post, [x, 23., 0.5, 0.5], 0., LOW + 4.);
    }
    s.climb(
        GRANITE,
        Vec3::new(0., LOW, 30.4),
        Vec3::new(0., LOW + 0.3, 28.),
        6.,
        0.,
    );
    s.pines(Vec2::new(38., 29.5), 60, [10., 14.], |p| {
        (p.y < -27.6).then_some(LOW)
    });
}

/// One hall: a frame of posts, windows above and below in different sizes to make the air go
/// round, and the shelves. Fly in by the middle door.
fn stacks(s: &mut Site, z: f32) {
    let bays = 15;
    let bay = LONG / bays as f32;
    s.block(SALT_EARTH, [0., z, LONG, DEEP], FLOOR - 0.2, FLOOR + 0.12);
    for (face_z, low, high) in [(0.5 * DEEP, 1.9, 1.), (-0.5 * DEEP, 1., 1.9)] {
        let z = z + face_z;
        for i in 0..=bays {
            let x = bay * i as f32 - 0.5 * LONG;
            s.block(PLAIN.post, [x, z, 0.4, 0.4], FLOOR - 0.2, FLOOR + TALL);
        }
        for i in 0..bays {
            let x = bay * (i as f32 + 0.5) - 0.5 * LONG;
            if i == bays / 2 {
                s.block(LIME, [x, z, bay, 0.2], FLOOR + 3., FLOOR + TALL);
                continue;
            }
            // Between the two rows of slatted windows is plaster.
            let mid = FLOOR + 0.3 + low;
            s.block(LIME, [x, z, bay, 0.2], FLOOR - 0.1, FLOOR + 0.3);
            s.block(LIME, [x, z, bay, 0.2], mid, FLOOR + TALL - 0.3 - high);
            s.block(LIME, [x, z, bay, 0.2], FLOOR + TALL - 0.3, FLOOR + TALL);
            for k in 0..s.steps(8, 5, 3) {
                let n = s.steps(8, 5, 3) as f32;
                let u = x + bay * ((k as f32 + 0.5) / n - 0.5);
                s.block(PLAIN.post, [u, z, 0.12, 0.12], FLOOR + 0.2, mid + 0.1);
                let hi = FLOOR + TALL - 0.3;
                s.block(PLAIN.post, [u, z, 0.12, 0.12], hi - high - 0.1, hi + 0.1);
            }
        }
    }
    for side in [-1., 1.] {
        s.block(
            LIME,
            [side * 0.5 * LONG, z, 0.3, DEEP],
            FLOOR - 0.2,
            FLOOR + TALL,
        );
        // Shelves with a passage between them and round them.
        for v in [-1., 1.] {
            let x = side * 0.25 * LONG + side * 0.6;
            let row = [x, z + 1.75 * v, 0.5 * LONG - 4.4, 1.];
            for k in 0..5 {
                let y = FLOOR + 0.3 + 0.7 * k as f32;
                s.block(BLOCKS, row, y, y + 0.5);
                s.block(PLAIN.post, [x, row[1], row[2], 1.16], y - 0.1, y);
            }
        }
    }
    let (at, half) = (
        Vec3::new(0., FLOOR + 2.2, z),
        0.5 * Vec3::new(LONG, TALL, DEEP),
    );
    s.m.light(at, 0.5 * LONG, [at - half, at + half]);
    s.block(
        PLAIN.post,
        [0., z, LONG + 0.5, DEEP + 0.5],
        FLOOR + TALL,
        FLOOR + TALL + 0.5,
    );
    let p = Vec2::new(0., z);
    let half = Vec2::new(0.5 * LONG + 1.8, 0.5 * DEEP + 2.);
    let y = FLOOR + TALL + 0.5;
    s.swept_roof(TILE, p, half, half.x - 4.4, [y, 3.7]);
    s.ridge(LIME, p, half.x - 4.4, y + 3.7, 0.6);
}
