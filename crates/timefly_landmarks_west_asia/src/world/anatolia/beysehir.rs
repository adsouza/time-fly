//! The mosque of the lords Eşref at Beyşehir by its lake: earth-brown stone outside, and inside a
//! wood of 42 cedar trunks. In the middle is a pit that was filled with snow, to keep the hall cool
//! and the wood from cracking. A fly can go in.
//!
//! `+z` is the north end, `+x` west.
use super::*;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::maghreb::WAYS;
use crate::world::masonry::rumelia::{BEAM, PALE_STONE, pencil};

const TUFF: Colour = [178, 158, 128];
const TUFF_DARK: Colour = [150, 130, 104];
const CEDAR: Colour = [132, 92, 58];
const EARTH_ROOF: Colour = [156, 136, 100];
const TIN: Colour = [140, 146, 146];
const HALF: Vec2 = Vec2::new(15.9, 23.2);
const EAVES: f32 = 8.6;

pub(super) fn mosque(s: &mut Site) {
    let new = s.phase == Some("beylik");
    s.block(FLAGS, [0., 0., 42., 56.], 0., LOW);
    s.block(
        [150, 66, 54],
        [0., 0., 2. * HALF.x - 2., 2. * HALF.y - 2.],
        0.,
        LOW + 0.08,
    );
    s.with_finish(Finish::Stone, |s| {
        s.room(
            TUFF,
            [0., 0., 2. * HALF.x, 2. * HALF.y],
            1.1,
            [0., EAVES],
            [[2.2, 3.4], [0.; 2], [0.; 2], [2.4, 3.6]],
        );
        outside(s);
        portal(s);
        tomb(s);
        pencil(s, TUFF, Vec2::new(-9.4, HALF.y + 1.4), [1.5, 27.], true);
    });
    roof(s, new);
    s.with_finish(Finish::Timber, |s| hall(s));
}

/// Windows round the walls.
fn outside(s: &mut Site) {
    if !s.near() {
        return;
    }
    for (i, out) in WAYS.into_iter().enumerate() {
        let (long, deep, n) = if i % 2 == 0 {
            (HALF.y, HALF.x, 8)
        } else {
            (HALF.x, HALF.y, 5)
        };
        for k in 0..n {
            let u = 2. * long * ((k as f32 + 0.5) / n as f32 - 0.5);
            if i == 1 && k == 2 {
                continue;
            }
            for d in [0., 1.16] {
                let q = out * (deep - d) + out.perp() * u;
                let look = if d > 0. { -out } else { out };
                pane(s, [226, 208, 150], point(q, 5.6), look, [0.8, 1.5]);
            }
        }
    }
}

/// The carved gate, set slantwise over the corner nearest to the bazaar.
fn portal(s: &mut Site) {
    let p = Vec2::new(-HALF.x + 1.2, HALF.y - 0.6);
    s.placed(p, facing(Vec2::new(-0.6, 0.8)), |s| {
        s.bay(
            PALE_STONE,
            Vec2::new(0., 1.2),
            0.,
            [3.2, 7.4, 10.6],
            [3.9, 2.4],
            true,
        );
        s.block(TUFF_DARK, [0., 0., 7.1, 1.], 0., 10.);
        s.panel(BEAM, Vec2::new(0., 0.5), Vec2::Y, [1.9, 3.], LOW);
        for x in [-2.7, 2.7] {
            s.block(TUFF_DARK, [x, 2.44, 0.6, 0.14], LOW, 10.2);
        }
        s.block(TUFF_DARK, [0., 2.44, 6., 0.14], 9.6, 10.2);
    });
}

/// Lord Süleyman's tomb of 1301 against the east wall, eight sides under a cone.
fn tomb(s: &mut Site) {
    let p = Vec2::new(-HALF.x - 2.6, -4.);
    s.post(PALE_STONE, p, &[(3.1, 0.), (3.1, 6.4)], 8);
    s.post(TUFF_DARK, p, &[(3.4, 6.4), (3.3, 6.9), (0., 12.)], 8);
}

fn roof(s: &mut Site, new: bool) {
    let c = if new { EARTH_ROOF } else { TIN };
    let hole = 2.4;
    // Four slabs leave a square of light over the snow pit.
    let half = HALF + Vec2::splat(if new { 0.2 } else { 0.8 });
    for side in [-1., 1.] {
        let l = half.x - hole;
        s.block(
            CEDAR,
            [side * (hole + 0.5 * l), 0., l, 2. * half.y],
            EAVES,
            EAVES + 0.3,
        );
        let w = half.y - hole;
        s.block(
            CEDAR,
            [0., side * (hole + 0.5 * w), 2. * hole, w],
            EAVES,
            EAVES + 0.3,
        );
        if new {
            s.block(
                c,
                [side * (hole + 0.5 * l), 0., l, 2. * half.y],
                EAVES + 0.3,
                EAVES + 1.1,
            );
            s.block(
                c,
                [0., side * (hole + 0.5 * w), 2. * hole, w],
                EAVES + 0.3,
                EAVES + 1.1,
            );
        } else {
            // The metal roof of our own days, and its slopes.
            slope(s, c, side, [hole, half.x, half.y]);
            s.block(
                c,
                [0., side * (hole + 0.5 * w), 2. * hole, w],
                EAVES + 0.3,
                EAVES + 3.2,
            );
        }
    }
    let glass = [184, 206, 210];
    s.block(
        glass,
        [0., 0., 2. * hole + 0.6, 2. * hole + 0.6],
        EAVES + 3.2,
        EAVES + 3.5,
    );
    s.taper(
        glass,
        [0., 0., 2. * hole + 0.4, 2. * hole + 0.4],
        EAVES + 3.5,
        EAVES + 4.8,
        [0.3, 0.3],
    );
    for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
        s.block(CEDAR, [x * hole, z * hole, 0.3, 0.3], EAVES, EAVES + 3.3);
    }
}

/// One long slope of the roof, from the eaves on `side` up to the lantern, and its two ends.
fn slope(s: &mut Site, c: Colour, side: f32, [hole, far, long]: [f32; 3]) {
    let (lo, hi) = (EAVES + 0.3, EAVES + 3.2);
    let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
    let part = s.m.part(c);
    let top = [
        at(far, lo, -long),
        at(hole, hi, -long),
        at(hole, hi, long),
        at(far, lo, long),
    ];
    face(part, &top, Vec3::new(side * 0.2, 1., 0.));
    face(
        part,
        &[
            at(hole, lo, -hole),
            at(hole, hi, -hole),
            at(hole, hi, hole),
            at(hole, lo, hole),
        ],
        Vec3::X * -side,
    );
    for z in [-long, long] {
        face(
            part,
            &[at(far, lo, z), at(hole, hi, z), at(hole, lo, z)],
            Vec3::Z * z,
        );
    }
    for k in 0..5 {
        let t = (k as f32 + 0.5) / 5.;
        let y = hi - (hi - lo) * t;
        let size = Vec3::new(0.2 * (far - hole), y - lo, 2. * long);
        s.m.collide(at(hole + (far - hole) * t, 0.5 * (lo + y), 0.), size);
    }
}

/// Six rows of seven trunks, with stalactites carved at their tops, and long beams over them.
fn hall(s: &mut Site) {
    if !s.near() {
        return;
    }
    let n = s.steps(9, 6, 4);
    for i in 0..6 {
        let x = 4.7 * (i as f32 - 2.5);
        s.beam(
            CEDAR,
            Vec3::new(x, 8.2, 1. - HALF.y),
            Vec3::new(x, 8.2, HALF.y - 1.),
            0.3,
        );
        for k in 0..7 {
            let p = Vec2::new(x, 6.2 * (k as f32 - 3.));
            s.post(TUFF_DARK, p, &[(0.36, LOW), (0.36, LOW + 0.4)], n);
            s.post(
                CEDAR,
                p,
                &[(0.21, LOW + 0.3), (0.2, 7.), (0.55, 7.5), (0.55, 7.95)],
                n,
            );
        }
    }
    for k in 0..s.steps(24, 12, 0) {
        let z = (2. * HALF.y - 3.) * ((k as f32 + 0.5) / s.steps(24, 12, 1) as f32 - 0.5);
        if z.abs() > 2.6 {
            s.beam(
                CEDAR,
                Vec3::new(1.2 - HALF.x, 8.46, z),
                Vec3::new(HALF.x - 1.2, 8.46, z),
                0.12,
            );
        }
    }
    // The pit, its rail, the blue niche and the stair of the pulpit.
    s.room(CEDAR, [0., 0., 4.6, 4.6], 0.14, [LOW, 1.7], [[0.; 2]; 4]);
    s.block([232, 238, 240], [0., 0., 4.2, 4.2], 0., LOW + 0.2);
    let z = 1.2 - HALF.y;
    s.block(TURQUOISE, [0., z, 5., 0.3], LOW, 6.6);
    s.panel(COBALT, Vec2::new(0., z + 0.18), Vec2::Y, [2.2, 4.6], LOW);
    s.climb(
        CEDAR,
        Vec3::new(5.2, LOW, z + 5.),
        Vec3::new(5.2, 3.6, z + 1.),
        1.,
        LOW,
    );
    s.block(CEDAR, [5.2, z + 0.7, 1.1, 1.1], LOW, 3.7);
}
