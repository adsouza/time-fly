//! The castle inside the Portuguese fort of Mazagan, now El Jadida, and the cistern in the middle of
//! it: 25 columns that stand in a few centimetres of water under one round hole in the roof. A fly
//! can go in, by the door or by the hole.
//!
//! `+z` is the side of the street door.
use super::*;

const WALL: Colour = [206, 180, 138];
const DAMP: Colour = [148, 124, 90];
const RIB: Colour = [176, 146, 104];
const MIRROR: Colour = [58, 70, 62];
const HALL: f32 = 33.;
const ROOF_LO: f32 = 6.9;
const ROOF_HI: f32 = 7.6;

pub(super) fn castle(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 58., 58.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let door = [2.6, 3.6];
        s.room(
            WALL,
            [0., 0., 38., 38.],
            2.5,
            [0., 9.2],
            [[0.; 2], [0.; 2], [0.; 2], door],
        );
        towers(s, stage);
        if stage == "castle" {
            court(s);
        } else {
            cistern(s);
        }
    });
    s.teeth(WALL, [0., 0., 38., 38.], 9.2, 2.6);
    // The porch over the door.
    for x in [-2., 2.] {
        s.block(RIB, [x, 19.3, 0.8, 0.8], 0., 4.4);
    }
    s.block(RIB, [0., 19.3, 5.6, 1.], 4.4, 5.2);
}

/// A round tower at each corner. One was blown up when the Portuguese left; another carries a
/// little belfry.
fn towers(s: &mut Site, stage: &str) {
    let n = s.steps(18, 12, 7);
    for (i, [x, z]) in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z) * 19.6;
        let h = if stage == "now" && i == 2 { 6.4 } else { 12.4 };
        s.post(
            WALL,
            p,
            &[(5.6, 0.), (4.9, h - 1.2), (5.2, h - 1.), (5.2, h)],
            n,
        );
        if h > 10. {
            for k in 0..s.steps(9, 6, 0) {
                let q = p + radial(k, 9) * 4.7;
                s.block(WALL, [q.x, q.y, 1.2, 1.2], h, h + 1.1);
            }
        }
        if stage == "now" && i == 0 {
            // The nest that gave the Tower of the Stork its name.
            s.post(TIMBER, p, &[(1.1, h), (1.4, h + 0.7), (0.9, h + 0.8)], n);
        }
    }
}

/// Before the roof was closed: a yard with rooms round it.
fn court(s: &mut Site) {
    ring(s, WALL, [0., 0., HALL, HALL], [0., 0., 19., 19.], [0., 6.]);
    for side in [-1., 1.] {
        let ends = [Vec2::new(-9., side * 9.5), Vec2::new(9., side * 9.5)];
        s.blind(NIGHT, ends, Vec2::Y * -side, 5, [LOW, 2., 3.4]);
    }
    s.post(
        FLAGS,
        Vec2::ZERO,
        &[(1.5, 0.), (1.5, 1.5)],
        s.steps(10, 7, 5),
    );
}

fn cistern(s: &mut Site) {
    s.block(MIRROR, [0., 0., HALL, HALL], 0., LOW + 0.04);
    // The roof, with its eye.
    ring(
        s,
        WALL,
        [0., 0., HALL, HALL],
        [0., 0., 3.5, 3.5],
        [ROOF_LO, ROOF_HI],
    );
    s.ring(RIB, Vec2::ZERO, [1.75, 2.3], ROOF_HI, ROOF_HI + 0.8);
    if !s.near() {
        return;
    }
    let bay = HALL / 6.;
    for i in 0..5 {
        let x = bay * (i as f32 - 2.);
        for k in 0..6 {
            let z = bay * (k as f32 - 2.5);
            for turn in [0., 0.5 * PI] {
                let at = if turn == 0. {
                    Vec2::new(z, x)
                } else {
                    Vec2::new(x, z)
                };
                s.placed(at, turn, |s| {
                    // Arches spring from low heads: the columns are short and stout.
                    let line = [bay - 0.9, 6.1, ROOF_LO];
                    s.bay(DAMP, Vec2::ZERO, 2.8, line, [0.9, 0.8], false);
                });
            }
        }
        for k in 0..5 {
            let p = Vec2::new(x, bay * (k as f32 - 2.));
            let n = s.steps(12, 7, 4);
            let line = [(0.72, 0.), (0.6, 1.1), (0.55, 2.5), (0.78, 2.9)];
            s.post(RIB, p, &line, n);
        }
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let at = Vec3::new(9. * x, 4.4, 9. * z);
            s.m.light(
                at,
                14.,
                [Vec3::new(-16.4, 0.5, -16.4), Vec3::new(16.4, ROOF_LO, 16.4)],
            );
        }
    }
}
