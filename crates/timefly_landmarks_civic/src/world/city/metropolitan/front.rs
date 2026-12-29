//! The front on Fifth Avenue: Richard Morris Hunt's middle of 1902, with three great arches
//! between four pairs of columns, and McKim, Mead and White's long wings of 1911 to 1926.
use super::*;
use crate::parts::{lathe_caps, lathe_sides};

/// The middle's wall, and the middles of the pairs of columns before it.
const FACE: f32 = 77.6;
const PAIRS: [f32; 4] = [-28.6, -9.7, 9.7, 28.6];
const ORDER: [f32; 2] = [8., 18.6];
/// The doors in the middle arch: from, to and their head.
pub(super) const DOORS: [[f32; 3]; 3] = [[-4.6, -1.9, 9.], [-1.35, 1.35, 9.], [1.9, 4.6, 9.]];
const RED_BANNER: Colour = [168, 44, 42];

pub(super) fn draw(s: &mut Site) {
    steps(s);
    columns(s);
    attic(s);
    if s.near() {
        arches(s);
        long_walls(s);
    }
    plaza(s);
}

/// The steps that everybody sits on, down to the avenue on three sides.
fn steps(s: &mut Site) {
    let n = s.steps(8, 8, 3);
    for k in 0..n {
        let t = |k: usize| k as f32 / n as f32;
        let (out, top) = (1. - t(k), LEVEL * t(k + 1));
        let half = 13.5 + 10.5 * out;
        s.block(MARBLE, rect([-half, half, FACE, 84. + 16. * out]), 0., top);
    }
    if s.near() {
        for x in [-4.5, 4.5] {
            for y in [0.95, 0.5] {
                let (a, b) = (v(x, LEVEL + y, 84.4), v(x, 0.6 + y, 98.6));
                crate::parts::wire(s.m.part(BRONZE), a, b, 0.04);
            }
        }
    }
}

/// The four pairs of Corinthian columns on their high pedestals, each under its own piece of
/// entablature with a heap of blocks on it that was never carved.
fn columns(s: &mut Site) {
    let n = s.steps(14, 8, 6);
    let [foot, head] = ORDER;
    for mid in PAIRS {
        let base = rect([mid - 3.2, mid + 3.2, FACE - 0.2, 81.4]);
        s.block(LIMESTONE, base, 0., foot - 0.4);
        s.course(TRIM, base, [foot - 0.4, foot], 0.2);
        for x in [mid - 1.75, mid + 1.75] {
            let c = v2(x, 79.7);
            let shaft = [
                (1.02, foot),
                (1.02, foot + 0.35),
                (0.86, foot + 0.6),
                (0.86, foot + 3.),
                (0.72, head - 1.5),
            ];
            lathe_sides(s.m.round_part(LIMESTONE), c, &shaft, n, 0.);
            let cap = [(0.72, head - 1.5), (0.86, head - 0.9), (1.2, head)];
            lathe_sides(s.m.round_part(TRIM), c, &cap, n, 0.);
            if s.full() {
                leaves(s, c, head);
            }
            s.m.collide(point(c, (foot + head) / 2.), v(1.7, head - foot, 1.7));
        }
        let over = [mid - 3.4, mid + 3.4, FACE - 0.2, 81.2];
        s.block(LIMESTONE, rect(over), head, 20.8);
        s.course(TRIM, rect(over), [20.8, 21.7], 0.7);
        // The unfinished blocks.
        for (k, (half, y)) in [(2.7, 21.7), (1.9, 23.2), (1.1, 24.6)]
            .into_iter()
            .enumerate()
        {
            let [z0, z1] = [FACE + 0.1, FACE + 0.6 + 1.15 * half];
            let c = if k % 2 == 0 { TRIM } else { LIMESTONE };
            s.block(c, rect([mid - half, mid + half, z0, z1]), y, y + 1.5);
        }
    }
}

/// The curled leaves of a Corinthian capital.
fn leaves(s: &mut Site, c: Vec2, head: f32) {
    let b = s.m.part(TRIM);
    for k in 0..8 {
        let out = Vec2::from_angle(TAU * k as f32 / 8.);
        let side = out.perp() * 0.22;
        let at = |r: f32, y: f32, u: f32| point(c + out * r + side * u, head - 1.5 + y);
        let up = [
            at(0.76, 0.1, -1.),
            at(0.76, 0.1, 1.),
            at(1., 0.8, 0.8),
            at(1., 0.8, -0.8),
        ];
        face(b, &up, point(out, -0.3));
        let tip = [at(1., 0.8, -0.8), at(1., 0.8, 0.8), at(1.16, 0.62, 0.)];
        face(b, &tip, point(out, 0.6));
    }
}

/// The entablature between the pairs, the high attic over it and its crest of masks.
fn attic(s: &mut Site) {
    let wall = Wall::new([0., FACE], [0., 1.], s.lod);
    if !s.near() {
        return;
    }
    let b = s.m.part(LIMESTONE);
    wall.rib(b, [-31.9, 31.9], [18.6, 20.8], 0.5);
    let b = s.m.part(TRIM);
    wall.rib(b, [-31.9, 31.9], [20.8, 21.5], 1.1);
    wall.rib(b, [-31.9, 31.9], [25.3, 26.2], 0.8);
    for u in bays(63., s.steps(33, 11, 0)) {
        wall.bar(
            s.m.part(LIMESTONE),
            [u - 0.35, u + 0.35],
            [26.2, 27.4],
            [0.1, 0.7],
        );
    }
    if s.full() {
        for u in bays(63., 80) {
            wall.bar(
                s.m.part(TRIM),
                [u - 0.14, u + 0.14],
                [20.4, 20.8],
                [0.5, 0.95],
            );
        }
    }
}

/// The three arches: a lattice of bronze over the doors, and over windows either side of them.
fn arches(s: &mut Site) {
    let wall = Wall::new([0., FACE], [0., 1.], s.lod);
    for (k, u) in [-19.15, 0., 19.15].into_iter().enumerate() {
        let o = Opening::new(u, 10.4, LEVEL, 17.2, Head::Round);
        let lunette = Opening { lo: 10.4, ..o };
        wall.pane(s.m.part(PANE), lunette, 0.05);
        let part = s.m.part(TRIM);
        wall.frame(part, o, 0.9, 0.45);
        // The keystone.
        wall.rib(part, [u - 0.5, u + 0.5], [16.8, 18.6], 0.7);
        wall.rib(part, [u - 5.2, u + 5.2], [9.7, 10.5], 0.35);
        let spring = o.hi - o.w / 2.;
        for d in bays(o.w, 7) {
            let tall = spring + (27.04 - d * d).max(0.).sqrt() - 0.1;
            wall.rib(
                s.m.part(BRONZE),
                [u + d - 0.06, u + d + 0.06],
                [10.5, tall],
                0.13,
            );
        }
        for y in [11.6, 12.7, 13.8, 14.9] {
            let half = if y > spring {
                (27.04 - (y - spring).powi(2)).sqrt()
            } else {
                5.2
            };
            wall.rib(s.m.part(BRONZE), [u - half, u + half], [y, y + 0.1], 0.13);
        }
        if k == 1 {
            continue;
        }
        for d in [-3.2, 0., 3.2] {
            let low = Opening::new(u + d, 1.9, LEVEL + 0.9, 9., Head::Flat);
            s.window([PANE, TRIM], wall, low);
        }
        if s.phase != Some("avenue") {
            wall.rib(s.m.part(RED_BANNER), [u - 3.6, u + 3.6], [11.2, 14.6], 0.3);
        }
    }
    // Round medallions between the arches and the columns.
    for mid in PAIRS {
        let c = wall.point(mid, 14.2, 0.05);
        let ring: Vec<Vec3> = (0..12)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 12.))
            .map(|a| c + v(0.7 * a.x, 0.7 * a.y, 0.))
            .collect();
        face(s.m.part(TRIM), &ring, Vec3::Z);
        let niche = Opening::new(mid, 1.9, 8.2, 12.6, Head::Round);
        wall.pane(s.m.part([120, 112, 98]), niche, 0.06);
    }
}

/// The wings: a base with plain windows, a floor of tall arched ones, and between those of the
/// corner pavilions pilasters under a deep cornice.
fn long_walls(s: &mut Site) {
    let [sl, se, nl, ne] = [
        wings::SOUTH_LINK,
        wings::SOUTH_END,
        wings::NORTH_LINK,
        wings::NORTH_END,
    ];
    for (wing, n, corner) in [(sl, 9, false), (nl, 9, false), (se, 9, true), (ne, 9, true)] {
        let [x0, x1, _, z1] = wing;
        let wall = Wall::new([(x0 + x1) / 2., z1], [0., 1.], s.lod);
        storeys(s, wall, x1 - x0, n, corner);
    }
    for (x, out) in [(se[0], -1.), (ne[1], 1.)] {
        let wall = Wall::new([x, 68.], [out, 0.], s.lod);
        storeys(s, wall, 43., 6, true);
    }
    // The returns where the pavilions stand forward of the links.
    for (x, out) in [(-89., 1.), (90., -1.)] {
        let wall = Wall::new([x, 84.6], [out, 0.], s.lod);
        storeys(s, wall, 10.6, 1, true);
    }
}

fn storeys(s: &mut Site, wall: Wall, len: f32, n: usize, corner: bool) {
    let top = if corner { CORNER } else { EAVES };
    let along = [-len / 2., len / 2.];
    for u in bays(len, n) {
        s.window(
            [PANE, TRIM],
            wall,
            Opening::new(u, 1.7, 1.4, 3.6, Head::Flat),
        );
        s.window(
            [PANE, TRIM],
            wall,
            Opening::new(u, 2., 6.2, 10.2, Head::Flat),
        );
        s.window(
            [PANE, TRIM],
            wall,
            Opening::new(u, 2.3, 13.2, 17.8, Head::Round),
        );
        if s.full() && !corner {
            wall.gable(s.m.part(TRIM), [u, 3.], [10.6, 0.9], 0.4);
        }
    }
    let b = s.m.part(TRIM);
    wall.rib(b, along, [4.4, 5.], 0.45);
    wall.rib(b, along, [11.7, 12.4], 0.35);
    wall.rib(
        b,
        along,
        [top - 1.9, top - 0.9],
        if corner { 1.2 } else { 0.9 },
    );
    let b = s.m.part(LIMESTONE);
    wall.rib(b, along, [top - 0.9, top + 0.5], 0.1);
    if s.full() {
        // The joints of the rough base.
        for y in [1.1, 2.2, 3.3] {
            wall.rib(s.m.part([150, 142, 128]), along, [y, y + 0.07], 0.03);
        }
        if corner {
            for k in 0..=n {
                let u = (len - 1.4) * (k as f32 / n as f32 - 0.5);
                wall.rib(s.m.part(LIMESTONE), [u - 0.6, u + 0.6], [12.4, 19.8], 0.4);
                wall.rib(s.m.part(TRIM), [u - 0.75, u + 0.75], [19.8, 20.6], 0.6);
            }
        }
    }
}

/// The square fountains on the plaza, and its rows of trees.
fn plaza(s: &mut Site) {
    for x in [-39.5, 39.5] {
        s.block(BLACK, [x, 91.5, 13., 13.], 0., 0.85);
        s.with_finish(Finish::Pond, |s| {
            let b = s.m.part([60, 84, 92]);
            let p = |a: f32, c: f32| v(x + 6. * a, 0.9, 91.5 + 6. * c);
            face(
                b,
                &[p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)],
                Vec3::Y,
            );
        });
        if s.full() {
            for k in 0..24 {
                let d = Vec2::from_angle(TAU * k as f32 / 24.);
                let (a, m) = (v(x, 0.9, 91.5) + point(d * 4.6, 0.), v(x, 3.4, 91.5));
                let mid = a.lerp(m, 0.6) + Vec3::Y * 0.7;
                let b = s.m.part([206, 216, 220]);
                crate::parts::wire(b, a, mid, 0.05);
                crate::parts::wire(b, mid, m + point(d * 0.4, 0.), 0.04);
            }
        }
    }
    let rows: Vec<[f32; 2]> = [-86., -76., -66., -56., 56., 66., 76., 86.]
        .into_iter()
        .flat_map(|x| [[x, 88.], [x, 96.5]])
        .collect();
    trees(s, &rows, 8.5);
    if s.near() {
        // Two urns by the doors.
        let y = LEVEL;
        for x in [-6.4, 6.4] {
            let urn = [
                (0.5, y),
                (0.5, y + 1.),
                (0.25, y + 1.1),
                (0.7, y + 2.1),
                (0.45, y + 2.7),
            ];
            lathe_sides(s.m.round_part(GILT), v2(x, 80.8), &urn, 10, 0.);
            lathe_caps(s.m.round_part(GILT), v2(x, 80.8), &urn, 10, 0.);
            s.m.collide(v(x, y + 1.3, 80.8), v(1.2, 2.7, 1.2));
        }
    }
}
