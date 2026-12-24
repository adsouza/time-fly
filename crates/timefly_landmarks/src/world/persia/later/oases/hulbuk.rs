//! Hulbuk, the seat of the rulers of Khuttal: a citadel of brick on its own long hill beside the
//! town, with carved plaster, a hot floor and water in pipes. It burned in the 1060s. Its outer
//! wall has been built again on the old footings.
//!
//! `+x` runs south along the hill, `+z` looks west, out of the gate.
use super::*;

const HALF: Vec2 = Vec2::new(85., 31.);
/// The hill it stands on, and the wall's top.
const HILL: f32 = 7.;
const WALL: f32 = 16.;

pub(super) fn citadel(s: &mut Site) {
    let stage = s.phase.unwrap_or("walls");
    s.taper(LOESS, [0., 0., 184., 76.], 0., HILL, [172., 64.]);
    match stage {
        "palace" => {
            wall(s, BUFF);
            s.with_finish(Finish::Brick, palace);
        }
        "burned" => ruins(s, [1.2, 4.6], true),
        _ => {
            wall(s, [196, 164, 122]);
            ruins(s, [0.8, 1.9], false);
        }
    }
}

/// The wall round the hill's edge, a face of brick with half round towers, and the gate.
fn wall(s: &mut Site, c: Colour) {
    s.with_finish(Finish::Brick, |s| {
        let [l, w] = [2. * HALF.x, 2. * HALF.y];
        for side in [-1., 1.] {
            s.block(c, [side * (HALF.x - 1.), 0., 2., w], HILL - 6., WALL - 3.);
            if side < 0. {
                s.block(c, [0., 1. - HALF.y, l, 2.], HILL - 6., WALL - 3.);
            }
            let part = HALF.x - 6.;
            s.block(
                c,
                [side * (6. + 0.5 * part), HALF.y - 1., part, 2.],
                HILL - 6.,
                WALL - 3.,
            );
        }
        let n = s.steps(14, 8, 8);
        let foot = HILL - 6.;
        for i in 0..9 {
            let x = 21. * (i as f32 - 4.);
            for side in [-1., 1.] {
                if x.abs() < 4. && side > 0. {
                    continue;
                }
                let r = if i == 0 || i == 8 { 4.6 } else { 3.2 };
                let p = Vec2::new(x.clamp(1. - HALF.x, HALF.x - 1.), side * (HALF.y - 0.6));
                s.post(c, p, &[(r, foot), (0.86 * r, WALL - 1.6)], n);
            }
        }
        // Blind arches between the towers, on the side of the gate.
        if s.near() {
            for i in 0..8 {
                let x = 21. * (i as f32 - 3.5);
                if x.abs() > 11. {
                    let ends = [x - 6.4, x + 6.4].map(|x| Vec2::new(x, HALF.y));
                    s.blind(FIRED, ends, Vec2::Y, 3, [HILL + 0.4, 3., 4.6]);
                }
            }
        }
        for side in [-1., 1.] {
            s.post(
                c,
                Vec2::new(side * 6.4, HALF.y + 0.6),
                &[(1.9, foot), (1.6, WALL + 2.4)],
                n,
            );
        }
        let mid = Vec2::new(0., HALF.y - 0.4);
        s.bay(
            c,
            mid,
            HILL - 0.6,
            [8.5, HILL + 9.6, WALL + 3.4],
            [4., 4.],
            true,
        );
        s.block(FIRED, [0., mid.y + 2.04, 11.6, 0.2], WALL + 1.2, WALL + 2.6);
    });
    // The way up to it.
    let (a, b) = (Vec3::new(0., 0., 37.6), Vec3::new(0., HILL - 0.4, 32.4));
    s.climb(FLAGS, a, b, 8., 0.);
}

/// Two palaces, one before the other, each a ring of rooms round a paved court.
fn palace(s: &mut Site) {
    for (x, [l, w], c) in [(-46., [54., 46.], BUFF), (44., [58., 46.], FIRED)] {
        let court = [x, 0., 20., 20.];
        let top = HILL + 6.6;
        s.slab_round(c, [x, 0., l, w], &[court], HILL - 0.4, top);
        s.block(FLAGS, court, HILL - 0.4, HILL + 0.12);
        s.slab_round(
            PLASTER,
            [x, 0., l - 2., w - 2.],
            &[[x, 0., 22., 22.]],
            top,
            top + 0.3,
        );
        for side in [-1., 1.] {
            let z = side * 10.;
            let ends = [Vec2::new(x - 9., z), Vec2::new(x + 9., z)];
            s.blind(NIGHT, ends, Vec2::new(0., -side), 5, [HILL + 0.2, 2.4, 4.4]);
            let u = x + side * 10.;
            let ends = [Vec2::new(u, -9.), Vec2::new(u, 9.)];
            s.blind(NIGHT, ends, Vec2::new(-side, 0.), 5, [HILL + 0.2, 2.4, 4.4]);
            let hall = Vec2::new(x + side * 0.34 * l, 0.);
            s.block(c, [hall.x, 0., 12., 12.], top, top + 2.);
            s.onion(
                if side > 0. { TURQUOISE } else { WORN },
                hall,
                top + 2.,
                [4.8, 4.6],
                0.,
            );
        }
        s.cupolas(WORN, [x, 0., l - 3., w - 3.], top + 0.2, 5.6, |p| {
            let q = (p - Vec2::new(x, 0.)).abs();
            q.max_element() < 12. || (q.y < 8.6 && q.x > 0.2 * l)
        });
    }
    // A pool in the garden between them, and trees.
    s.block(FLAGS, [-1., 0., 12., 12.], HILL - 0.4, HILL + 0.3);
    s.block(WATER, [-1., 0., 10., 10.], HILL - 0.4, HILL + 0.36);
    for (x, z) in [(-10., -18.), (8., -18.), (-10., 16.), (8., 16.)] {
        s.tree(Vec2::new(x, z), HILL, 6.);
    }
}

/// The feet of the rooms, on top of the hill.
fn ruins(s: &mut Site, high: [f32; 2], burned: bool) {
    let c = if burned { SOOT } else { WORN };
    let lift = |s: &mut Site, at: [f32; 4], seed: usize| {
        let long = at[2].max(at[3]);
        let n = ((long / 7.) as usize).clamp(1, s.steps(7, 4, 1));
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32 - 0.5;
            let h = high[0] + (high[1] - high[0]) * spread(seed * 13 + i * 7);
            let mut part = at;
            if at[2] > at[3] {
                part[0] += at[2] * t;
                part[2] /= n as f32;
            } else {
                part[1] += at[3] * t;
                part[3] /= n as f32;
            }
            s.block(c, part, HILL - 0.4, HILL + h);
        }
    };
    for (k, x) in [-46., 44.].into_iter().enumerate() {
        for (i, half) in [27., 10.5].into_iter().enumerate() {
            let deep = if i == 0 { 22. } else { 10.5 };
            for (j, side) in [-1., 1.].into_iter().enumerate() {
                let seed = k * 31 + i * 11 + j * 5;
                lift(s, [x + side * half, 0., 1.8, 2. * deep], seed);
                lift(s, [x, side * deep, 2. * half - 1.8, 1.8], seed + 2);
            }
        }
        for i in 0..6 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let u = x + 9. * (i / 2) as f32 - 9.;
            lift(s, [u, side * 16.2, 1.4, 9.6], k * 41 + i * 17);
        }
    }
    if burned {
        for side in [-1., 1.] {
            lift(s, [0., side * (HALF.y - 1.), 168., 2.6], 7);
            lift(s, [side * (HALF.x - 1.), 0., 2.6, 58.], 9);
        }
    }
}
