//! The sculpted sand pit by G. Augustine Lynas (1999): 35 by 17 feet of concrete coloured and
//! grained as the sand it holds. A dragon's scaly body is its near wall, a fish and a turtle lie
//! beside it, and a bearded river god leans on the far wall with his arms spread along it.
//!
//! Carved in one ([`timefly_geom::sculpt`]). The solid's frame: `+x` to the harbour, `+z` to
//! Riverside Drive, the ground at `y` = 0.
use super::*;
use crate::sculpt::{carve, egg, limb, melt, quick_surface};

/// Its tones, from the hollows out to the open.
const TONES: [Colour; 3] = [[142, 118, 84], [184, 158, 118], [208, 184, 144]];
const SCALE: Colour = [150, 126, 92];
const SAND: Colour = [214, 194, 154];
const MIDDLE: Vec2 = Vec2::new(-24.4, 0.4);

/// A place on the plan enlarged, in the solid's frame.
fn pit([x, y]: [f32; 2]) -> Vec2 {
    plan([290. + x / 2.289, 280. + y / 2.289]) - MIDDLE
}

/// The dragon's body from where it dives into the paving, round the end of the pit, to its neck:
/// each joint's place and thickness.
#[rustfmt::skip]
const DRAGON: [([f32; 3], f32); 9] = [
    ([1.55, 0.02, 1.75], 0.20), ([1.90, 0.22, 1.10], 0.42), ([2.02, 0.26, 0.00], 0.50),
    ([1.90, 0.26, -1.30], 0.50), ([1.78, 0.24, -2.70], 0.47), ([1.45, 0.22, -4.00], 0.42),
    ([0.55, 0.22, -4.95], 0.36), ([-0.65, 0.40, -5.05], 0.32), ([-1.45, 0.80, -4.75], 0.30),
];

fn joints<const N: usize>(p: Vec3, chain: &[([f32; 3], f32); N], soft: f32) -> f32 {
    chain
        .windows(2)
        .map(|j| limb(p, j[0].0.into(), j[1].0.into(), [j[0].1, j[1].1]))
        .reduce(|a, b| melt(a, b, soft))
        .unwrap_or(f32::MAX)
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The dragon with its head turned back over the sand.
fn dragon(p: Vec3) -> f32 {
    let body = joints(p, &DRAGON, 0.2);
    // Its face looks along the pit: `q.x` across it, `q.z` ahead.
    let q = p - v(-1.55, 1.0, -4.45);
    let mirrored = v(q.x.abs(), q.y, q.z);
    let mut head = melt(
        egg(q, Vec3::ZERO, v(0.40, 0.34, 0.42)),
        egg(q, v(0., -0.12, 0.42), v(0.27, 0.2, 0.36)),
        0.16,
    );
    head = melt(
        head,
        egg(mirrored, v(0.22, 0.2, 0.16), v(0.15, 0.15, 0.17)),
        0.08,
    );
    head = melt(
        head,
        limb(q, v(0., 0.36, -0.2), v(0., 0.1, 0.55), [0.07, 0.05]),
        0.08,
    );
    head = carve(
        head,
        egg(mirrored, v(0.24, 0.17, 0.34), v(0.07, 0.07, 0.07)),
        0.04,
    );
    head = carve(
        head,
        egg(mirrored, v(0.1, -0.03, 0.76), v(0.045, 0.05, 0.08)),
        0.03,
    );
    head = carve(head, egg(q, v(0., -0.2, 0.66), v(0.3, 0.03, 0.28)), 0.04);
    melt(body, head, 0.2)
}

/// A fish's head and shoulders, lying with its snout to Riverside Drive.
fn fish(p: Vec3) -> f32 {
    let q = p - v(1.75, 0.22, 2.9);
    let mut d = melt(
        egg(q, v(0., 0.02, -0.25), v(0.52, 0.46, 0.75)),
        egg(q, v(0., -0.04, 0.45), v(0.36, 0.26, 0.55)),
        0.2,
    );
    let mirrored = v(q.x.abs(), q.y, q.z);
    let eye = egg(mirrored, v(0.36, 0.2, 0.2), v(0.13, 0.13, 0.13));
    // The gill's edge is a ridge behind the eye.
    let gill = {
        let r = (q.yz() - Vec2::new(0.04, -0.18)).length() - 0.32;
        (r * r + (d + 0.01).powi(2)).sqrt() - 0.045
    };
    d = carve(d, egg(q, v(0., -0.04, 0.85), v(0.5, 0.025, 0.42)), 0.04);
    melt(melt(d, eye, 0.03), gill, 0.04)
}

fn turtle(p: Vec3) -> f32 {
    let q = p - v(1.5, 0.08, 4.5);
    let mirrored = v(q.x, q.y, q.z.abs());
    let mut shell = egg(q, Vec3::ZERO, v(0.55, 0.42, 0.48));
    // Its plates are grooved apart.
    let grooves = (9.5 * q.x).cos().max((9.5 * q.z).cos());
    shell += 0.02 * (grooves - 0.75).max(0.) * 4.;
    let head = limb(q, v(0.45, 0.1, 0.), v(0.78, 0.2, 0.), [0.11, 0.13]);
    let paws = melt(
        limb(
            mirrored,
            v(0.3, 0.02, 0.35),
            v(0.55, -0.02, 0.58),
            [0.13, 0.09],
        ),
        limb(
            mirrored,
            v(-0.3, 0.02, 0.35),
            v(-0.5, -0.02, 0.56),
            [0.12, 0.08],
        ),
        0.03,
    );
    melt(melt(shell, head, 0.05), paws, 0.05)
}

/// How much larger than life the river god is.
const GOD: f32 = 1.3;

/// The river god on the far wall, facing the sand: `q.x` ahead, `q.z` across.
fn god(p: Vec3) -> f32 {
    let q = (p - v(-2.45, 1.05, 0.25)) / GOD;
    let mirrored = v(q.x, q.y, q.z.abs());
    let strands = 0.022 * (26. * q.z).sin();
    let mut d = egg(q, Vec3::ZERO, v(0.36, 0.44, 0.33));
    let hair = melt(
        egg(q, v(-0.12, 0.08, 0.), v(0.38, 0.46, 0.42)),
        egg(mirrored, v(-0.06, -0.35, 0.36), v(0.24, 0.48, 0.17)),
        0.12,
    ) - 0.02 * (30. * q.y + 6. * q.z.abs()).sin();
    let beard = egg(q, v(0.2, -0.52, 0.), v(0.24, 0.46, 0.3)) - strands;
    d = melt(melt(d, hair, 0.06), beard, 0.06);
    d = carve(
        d,
        egg(mirrored, v(0.36, 0.08, 0.13), v(0.08, 0.055, 0.085)),
        0.03,
    );
    d = melt(
        d,
        egg(mirrored, v(0.29, 0.07, 0.13), v(0.05, 0.045, 0.05)),
        0.01,
    );
    let brow = limb(
        mirrored,
        v(0.36, 0.16, 0.03),
        v(0.27, 0.17, 0.24),
        [0.045, 0.035],
    );
    let nose = limb(q, v(0.36, 0.12, 0.), v(0.42, -0.08, 0.), [0.04, 0.065]);
    let lip = limb(
        mirrored,
        v(0.4, -0.17, 0.),
        v(0.3, -0.26, 0.2),
        [0.05, 0.03],
    );
    d = [brow, nose, lip]
        .into_iter()
        .fold(d, |d, x| melt(d, x, 0.04));
    // His arms, along the wall.
    let arm = joints(
        v(q.x, q.y, q.z.abs()),
        &[
            ([-0.2, -0.3, 0.45], 0.22),
            ([-0.22, -0.2, 1.15], 0.19),
            ([-0.1, -0.24, 1.8], 0.15),
            ([0.05, -0.28, 2.2], 0.13),
        ],
        0.08,
    );
    melt(d, arm, 0.1) * GOD
}

/// The far wall and the heads and heaps along it, hollowed by caves on the sand's side.
fn wall(p: Vec3) -> f32 {
    let flat = v(p.x, p.y * 0.8, p.z);
    let mut d = joints(
        flat,
        &[
            ([1.0, 0.05, 5.3], 0.30),
            ([-0.3, 0.12, 5.6], 0.38),
            ([-1.7, 0.22, 5.0], 0.46),
            ([-2.6, 0.25, 3.4], 0.46),
            ([-2.75, 0.25, 0.5], 0.46),
            ([-2.7, 0.25, -2.4], 0.46),
            ([-2.2, 0.2, -4.4], 0.42),
        ],
        0.2,
    );
    // A head whose hair streams over the wall, and the domes of a village.
    let q = p - v(-1.6, 0.62, 4.55);
    let hair = 0.03 * (22. * (q.z + 0.5 * q.y) + 3. * q.x).sin();
    d = melt(d, egg(q, Vec3::ZERO, v(0.55, 0.5, 0.5)) - hair, 0.12);
    d = carve(d, egg(q, v(0.36, 0.02, -0.4), v(0.12, 0.08, 0.12)), 0.04);
    for (x, y, z, r) in [
        (-2.7, 0.72, -2.7, 0.3),
        (-2.75, 0.66, -3.35, 0.34),
        (-2.3, 0.6, -3.9, 0.28),
        (-2.8, 0.66, 3.1, 0.3),
    ] {
        d = melt(d, egg(p, v(x, y, z), v(r, 0.85 * r, r)), 0.07);
    }
    for (z, r) in [
        (-1.5, 0.2),
        (-2.3, 0.26),
        (-3.1, 0.22),
        (2.1, 0.24),
        (3.0, 0.2),
    ] {
        d = carve(d, egg(p, v(-2.25, 0.3, z), v(0.3, 1.2 * r, r)), 0.05);
    }
    d
}

pub(super) fn solid(p: Vec3) -> f32 {
    [dragon(p), fish(p), turtle(p), god(p)]
        .into_iter()
        .fold(wall(p), |d, figure| melt(d, figure, 0.07))
}

pub(super) const LO: Vec3 = Vec3::new(-3.5, -0.12, -5.7);
pub(super) const HI: Vec3 = Vec3::new(2.8, 1.78, 6.3);

pub(super) fn lay(s: &mut Site) {
    #[rustfmt::skip]
    let apron = [
        [318., 52.], [370., 65.], [392., 98.], [388., 140.], [390., 185.], [400., 220.],
        [396., 260.], [374., 296.], [330., 313.], [288., 306.], [266., 275.], [260., 240.],
        [264., 200.], [266., 160.], [264., 120.], [268., 85.], [290., 62.],
    ];
    #[rustfmt::skip]
    let sand = [
        [330., 74.], [362., 84.], [374., 120.], [372., 160.], [370., 200.], [372., 240.],
        [360., 280.], [325., 296.], [292., 284.], [280., 240.], [280., 190.], [280., 140.],
        [286., 96.],
    ];
    let ring = |places: &[[f32; 2]], n: usize| -> Vec<Vec2> {
        let through: Vec<Vec2> = places.iter().map(|&p| pit(p) + MIDDLE).collect();
        curved(&through, n)
    };
    let n = s.steps(3, 2, 1);
    patch(s, TONES[1], &ring(&apron, n), 1);
    patch(s, SAND, &ring(&sand, n), 2);
    let cell = [0.075, 0.16, 0.32][s.steps(0, 1, 2)];
    let base = point(MIDDLE, GROUND);
    let skin = quick_surface(solid, LO, HI, cell);
    for (tone, c) in skin.by_openness(solid, 0.14).into_iter().zip(TONES) {
        let part = s.m.smooth_part(c);
        for t in tone {
            part.add(&t.map(|p| p + base), &[[0, 1, 2]]);
        }
    }
    if s.near() {
        scales(s, base);
    }
    colliders(s, base);
}

/// The dragon's scales: a comb of shallow cups all over its back.
fn scales(s: &mut Site, base: Vec3) {
    const CUP_M: f32 = 0.15;
    let part = s.m.part(SCALE);
    let mut row = 0;
    for pair in DRAGON[1..].windows(2) {
        let [(a, ra), (b, rb)] = [pair[0], pair[1]].map(|(p, r)| (Vec3::from(p), r));
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize();
        let up = side.cross(along);
        let rows = (a.distance(b) / (0.87 * CUP_M)).round().max(1.) as usize;
        for k in 0..rows {
            row += 1;
            let t = k as f32 / rows as f32;
            let (at, r) = (a.lerp(b, t), ra + (rb - ra) * t);
            let cups = (PI * r / CUP_M) as usize;
            for i in 0..cups {
                let turn = PI * (i as f32 + 0.5 * (row % 2) as f32 + 0.25) / cups as f32;
                let out = side * turn.cos() + up * turn.sin();
                // Out to the skin, unless something else covers the back there.
                let mut mid = at + out * r;
                for _ in 0..4 {
                    mid -= out * solid(mid);
                }
                if mid.distance(at) > r + 0.12 {
                    continue;
                }
                let mid = mid + out * 0.012 + base;
                let over = along.cross(out);
                let rim: Vec<Vec3> = (0..6)
                    .map(|k| {
                        let q = radial(k, 6) * 0.38 * CUP_M;
                        mid + along * q.x + over * q.y
                    })
                    .collect();
                face(part, &rim, out);
            }
        }
    }
}

fn colliders(s: &mut Site, base: Vec3) {
    // Boxes under the skin, wherever the solid fills a third of a metre.
    let step = 0.4;
    let count = |lo: f32, hi: f32| ((hi - lo) / step) as usize;
    for i in 0..count(LO.x, HI.x) {
        for k in 0..count(LO.z, HI.z) {
            let at = |y: f32| {
                v(
                    LO.x + (i as f32 + 0.5) * step,
                    y,
                    LO.z + (k as f32 + 0.5) * step,
                )
            };
            let top = (0..14)
                .map(|n| 1.5 - 0.1 * n as f32)
                .find(|&y| solid(at(y)) < 0.);
            if let Some(top) = top {
                s.m.collide(at(0.5 * top) + base, v(step, top, step));
            }
        }
    }
}
