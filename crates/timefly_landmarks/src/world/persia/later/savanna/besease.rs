//! The shrine at Besease, one of the last houses of the Asante as they used to be: four rooms round a
//! yard under steep roofs of palm leaf, red and polished below, white above, and full of patterns.
//!
//! `+x` is about east, `+z` south.
use super::*;

const EARTH: Colour = [172, 104, 72];

/// How far the rooms' middles stand from the yard's, and how deep a room is.
const OUT: f32 = 6.4;
const DEEP: f32 = 4.;
const LONG: f32 = 8.6;

pub(super) fn shrine(s: &mut Site) {
    let now = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        for (i, out) in WAYS.into_iter().enumerate() {
            s.placed(out * OUT, facing(-out), |s| wing(s, i, now));
        }
        // Short walls close the corners, one with the way in.
        for (i, (x, z)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .into_iter()
            .enumerate()
        {
            let a = Vec2::new(x * (0.5 * LONG + 0.04), z * (OUT + 1.5));
            let b = Vec2::new(x * (OUT + 1.5), z * (0.5 * LONG + 0.04));
            let corner = Vec2::new(x, z) * (OUT + 1.5);
            for ends in [[a, corner], [corner, b]] {
                let from = if i == 2 && ends[0] == a {
                    ends[0].lerp(ends[1], 0.4)
                } else {
                    ends[0]
                };
                mudwall(s, KAOLIN, [from, ends[1]], 0.3, [0., 2.5]);
                mudwall(s, OXBLOOD, [from, ends[1]], 0.42, [0., 1.1]);
            }
        }
        s.block(EARTH, [0., 0., 4.4, 4.4], 0., 0.4);
        // The altar in the yard: a forked branch with a bowl.
        s.rod(PALM, Vec3::ZERO, Vec3::Y * 1.7, 0.1);
        s.post(
            SOOT,
            Vec2::ZERO,
            &[(0.15, 1.6), (0.4, 1.9)],
            s.steps(8, 6, 4),
        );
        s.tree(Vec2::new(10.6, -10.6), 0., 6.5);
    });
}

/// One room, its front, `+z`, open to the yard between thick posts; the shrine's own is walled with
/// lattice. In this frame the yard lies at `+z`.
fn wing(s: &mut Site, i: usize, now: bool) {
    let floor = [0.9, 0.62, 0.62, 0.62][i];
    let eaves = 3.2;
    let back = -0.5 * DEEP;
    s.block(OXBLOOD, [0., 0., LONG, DEEP], 0., floor);
    s.block(KAOLIN, [0., back + 0.15, LONG, 0.3], floor, eaves);
    s.block(OXBLOOD, [0., back + 0.1, LONG + 0.1, 0.3], 0., 1.4);
    for x in [-1., 1.] {
        s.block(
            KAOLIN,
            [x * (0.5 * LONG - 0.15), 0., 0.3, DEEP],
            floor,
            eaves,
        );
    }
    let front = 0.5 * DEEP - 0.3;
    for k in 0..4 {
        let x = (LONG - 0.8) * (k as f32 / 3. - 0.5);
        s.block(OXBLOOD, [x, front, 0.75, 0.6], 0., floor + 0.8);
        s.block(KAOLIN, [x, front, 0.62, 0.5], floor + 0.8, eaves);
    }
    if i == 0 {
        for x in [-1., 1.] {
            lattice(s, Vec2::new(x * 0.333 * (LONG - 0.8), front), floor);
        }
        s.climb(
            OXBLOOD,
            Vec3::new(0., 0., front + 1.1),
            Vec3::new(0., floor, front + 0.2),
            1.6,
            0.,
        );
    }
    // The roof: as steep as a tent of palm leaf once, and again since 1998.
    let c = if now { STRAW } else { STRAW_DARK };
    let size = [LONG + 1.4, DEEP + 1.5];
    s.block(c, [0., 0., size[0], size[1]], eaves - 0.3, eaves);
    s.taper(
        c,
        [0., 0., size[0], size[1]],
        eaves,
        eaves + 3.6,
        [size[0] - 1.6, 0.3],
    );
    s.block(
        PALM,
        [0., 0., size[0] - 1.8, 0.4],
        eaves + 3.45,
        eaves + 3.75,
    );
    if s.near() {
        for k in 0..5 {
            let x = 1.6 * (k as f32 - 2.);
            curl(s, Vec2::new(x, back - 0.05), k + i);
        }
    }
}

/// The open-work screen of the shrine room: crossed laths plastered with clay.
fn lattice(s: &mut Site, p: Vec2, floor: f32) {
    let (wide, hi) = (2., floor + 2.2);
    if !s.near() {
        s.block(KAOLIN, [p.x, p.y, wide, 0.15], floor, hi);
        return;
    }
    for k in 0..5 {
        let u = wide * (k as f32 / 4. - 0.5);
        for up in [-1., 1.] {
            let b = (u + up * 1.1).clamp(-0.5 * wide, 0.5 * wide);
            let share = (b - u).abs() / 1.1;
            let a = Vec3::new(p.x + u, floor, p.y);
            s.rod(
                KAOLIN,
                a,
                Vec3::new(p.x + b, floor + share * (hi - floor), p.y),
                0.09,
            );
        }
    }
}

/// A spiral in relief on the outer red wall, in the way of the gold weights.
fn curl(s: &mut Site, p: Vec2, seed: usize) {
    let n = s.steps(12, 6, 3);
    let turn = if seed.is_multiple_of(2) { 1. } else { -1. };
    let at = |t: f32| {
        let a = turn * 2.4 * PI * t;
        Vec3::new(p.x + 0.52 * t * a.cos(), 0.72 + 0.52 * t * a.sin(), p.y)
    };
    for k in 0..n {
        s.rod(
            EARTH,
            at(k as f32 / n as f32),
            at((k + 1) as f32 / n as f32),
            0.07,
        );
    }
}
