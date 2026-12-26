//! The house of the Hidi, Sukur's chief and priest, on a plateau in the Mandara Mountains: a maze of
//! walls laid without mortar, round houses, pens sunk in the ground for bulls, and a paved way that
//! climbs to its gate.
//!
//! `+x` is east, `+z` south. The gate looks north.
use super::*;

const GRANITE: Colour = [152, 138, 122];
const DARK: Colour = [122, 110, 98];
const SLAB: Colour = [176, 164, 146];
const MUD: Colour = [164, 122, 90];

/// Round houses `[x, z, radius]`.
const HOUSES: [[f32; 3]; 17] = [
    [-20., -14., 2.4],
    [-13., -18., 2.1],
    [-24., -4., 2.2],
    [-16., -4., 2.7],
    [-22., 7., 2.2],
    [-14., 14., 2.4],
    [-6., 19., 2.1],
    [4., 20., 2.4],
    [13., 16., 2.2],
    [21., 9., 2.5],
    [24., -2., 2.1],
    [19., -12., 2.3],
    [11., -18., 2.1],
    [2., 2., 3.1],
    [10., 5., 2.2],
    [-4., 9., 2.1],
    [9., -6., 2.4],
];

pub(super) fn palace(s: &mut Site) {
    let small = s.phase == Some("built");
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(48, 30, 18);
        ringwall(s, &oval(Vec2::new(30., 25.), n, 0.05, 2), [1.1, 2.6], true);
        ringwall(
            s,
            &oval(Vec2::new(17., 13.), n / 2, 0.1, 5),
            [0.8, 2.],
            false,
        );
        gate(s);
        spokes(s);
        pens(s);
        way(s);
    });
    s.with_finish(Finish::Plaster, |s| {
        for (i, [x, z, r]) in HOUSES.into_iter().enumerate() {
            if small && i % 3 == 1 {
                continue;
            }
            let p = Vec2::new(x, z);
            hut(
                s,
                [if i % 2 == 0 { GRANITE } else { MUD }, STRAW],
                p,
                0.,
                [r, 1.9, 1.15 * r],
            );
            if s.near() {
                let out = -p.normalize_or(Vec2::Y);
                s.panel(SHADE, p + out * 0.96 * r, out, [0.8, 1.3], LOW - 0.5);
            }
            if i % 2 == 0 {
                store(s, p + p.perp().normalize_or(Vec2::X) * (r + 1.6));
            }
        }
    });
    for i in 0..5 {
        let p = Vec2::from_angle(0.6 + 1.2 * i as f32) * Vec2::new(33., 28.);
        s.tree(p, 0., 6. + 4. * spread(i));
    }
}

/// A wall of rough stones round `line`, open to the north where the gate is.
fn ringwall(s: &mut Site, line: &[Vec2], [t, h]: [f32; 2], gate: bool) {
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let mid = 0.5 * (a + b);
        let open = if gate {
            mid.y < 0. && mid.x.abs() < 2.4
        } else {
            mid.y < 0. && mid.x.abs() < 2. || mid.y > 0. && mid.x.abs() < 1.8
        };
        if open {
            continue;
        }
        let c = if i % 3 == 0 { DARK } else { GRANITE };
        mudwall(s, c, [a, b], t, [0., h * (0.85 + 0.3 * spread(i * 7))]);
    }
}

/// Two great slabs on end beside the way in, and a sill of stone.
fn gate(s: &mut Site) {
    for x in [-2.2, 2.2] {
        s.taper(SLAB, [x, -24.6, 0.7, 1.5], 0., 3.3, [0.45, 0.9]);
        s.block(GRANITE, [1.6 * x, -24., 1.8, 2.6], 0., 2.7);
    }
    s.block(SLAB, [0., -22.6, 3.4, 0.4], 0., LOW + 0.15);
}

/// Walls between the courts.
fn spokes(s: &mut Site) {
    for (i, [a, len]) in [
        [0.5, 11.],
        [1.35, 10.],
        [2.5, 9.],
        [3.35, 12.],
        [4.1, 8.],
        [5.6, 9.],
    ]
    .into_iter()
    .enumerate()
    {
        let way = Vec2::from_angle(a);
        let from = way * Vec2::new(16., 12.5);
        let to = from + way * len * Vec2::new(1., 0.9);
        mudwall(
            s,
            if i % 2 == 0 { GRANITE } else { DARK },
            [from, to],
            0.8,
            [0., 1.9],
        );
    }
}

/// Pens for the bulls that are fattened for a feast, roofed with beams and earth.
fn pens(s: &mut Site) {
    for (x, z) in [(-7., -8.), (15., 1.)] {
        let n = s.steps(14, 9, 6);
        let at = Vec2::new(x, z);
        s.post(GRANITE, at, &[(2.4, 0.), (2.2, 1.5)], n);
        s.post(MUD, at, &[(2.5, 1.5), (1.9, 1.85), (0., 2.1)], n);
        s.panel(SHADE, at + Vec2::new(0., 2.3), Vec2::Y, [0.9, 1.], 0.1);
    }
}

/// The paved way, nearly 6 m wide, up to the gate in low steps.
fn way(s: &mut Site) {
    let rows = s.steps(16, 10, 5);
    for i in 0..rows {
        let z = -26.4 - 13. * (i as f32 + 0.5) / rows as f32;
        for k in 0..s.steps(5, 3, 1) {
            let n = s.steps(5, 3, 1) as f32;
            let x = 5.7 * ((k as f32 + 0.5) / n - 0.5);
            let l = 5.7 / n - 0.14;
            let c = if (i + k) % 3 == 0 { GRANITE } else { SLAB };
            s.block(
                c,
                [x, z, l, 13. / rows as f32 - 0.1],
                0.,
                LOW - 0.08 + 0.08 * spread(i * 5 + k),
            );
        }
    }
    for x in [-3.3, 3.3] {
        mudwall(
            s,
            DARK,
            [Vec2::new(x, -26.), Vec2::new(x, -39.)],
            0.6,
            [0., 1.2],
        );
    }
}

/// A tall jar of mud for grain, under its own hat.
fn store(s: &mut Site, p: Vec2) {
    let n = s.steps(9, 6, 4);
    s.post(MUD, p, &[(0.5, 0.), (0.85, 0.9), (0.75, 2.1)], n);
    s.post(STRAW_DARK, p, &[(1.15, 2.), (0., 3.1)], n);
}
