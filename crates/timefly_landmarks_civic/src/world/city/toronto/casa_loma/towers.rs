//! The castle's three towers, no two alike, and its turrets.
use super::*;
use crate::world::facade::{Head, Opening, Wall};

/// The round towers at the terrace's two ends, and the square one over the doors.
pub(super) const SCOTTISH: [f32; 2] = [18.3, 18.7];
pub(super) const NORMAN: [f32; 2] = [-31.9, 10.7];
const SQUARE: [f32; 4] = [-12.4, -5.3, -11.7, -5.1];

pub(super) fn draw(s: &mut Site) {
    scottish(s);
    norman(s);
    square(s);
    crown(s);
    // The red-capped turret by the stepped gable, on its corbel.
    let at = [4.6, 17.6];
    s.turn(CAST, at, &[(1.2, 5.5), (2.4, 7.)]);
    castles::round(
        &mut s.m,
        SANDSTONE,
        at.into(),
        &[(2.45, 7.), (2.45, 17.6)],
        8,
    );
    castles::round(&mut s.m, CAST, at.into(), &[(2.6, 17.6), (2.6, 19.4)], 8);
    castles::round(&mut s.m, TILES, at.into(), &[(2.95, 19.4), (0.15, 24.2)], 8);
    s.roundel(CAST, at, &[(0.12, 24.1), (0.16, 24.6), (0., 25.2)]);
    ring_windows(
        s,
        at,
        2.27,
        &[[7.6, 9.6], [11.2, 13.2], [14.8, 16.8]],
        &[0.25, 0.75, 1.25],
    );
    // Slim turrets elsewhere.
    for (at, r, foot, top) in [
        ([-31.2, 23.6], 1.1, 8., 18.4),
        ([-32.6, -3.4], 1., 14., 18.2),
        ([-32.6, 1.5], 1., 14., 18.2),
        ([18.4, -3.6], 1.7, 6.9, 20.),
    ] {
        let line = [
            (0.3 * r, foot - 1.),
            (r, foot),
            (r, top - 0.9),
            (1.2 * r, top - 0.6),
            (1.2 * r, top),
        ];
        s.turn(CAST, at, &line);
        s.turn(
            CAST,
            at,
            &[(0.95 * r, top), (0.12, top + 1.9 * r), (0., top + 2.4 * r)],
        );
    }
}

/// Merlons round a tower's top, `n` of them, on the ring from `r[0]` to `r[1]` out.
fn merlons(s: &mut Site, c: [f32; 2], r: [f32; 2], y: [f32; 2], n: usize) {
    if !s.near() {
        s.turn(CAST, c, &[(r[1], y[0]), (r[1], y[0] + 0.6 * (y[1] - y[0]))]);
        return;
    }
    let half = PI * r[1] / n as f32 * 0.55;
    for k in 0..n {
        let wall = Wall::round(c.into(), r[1], TAU * (k as f32 + 0.5) / n as f32, s.lod);
        let part = s.m.part(CAST);
        wall.bar(part, [-half, half], y, [r[0] - r[1], 0.]);
    }
}

/// Corbels under an overhanging parapet: brackets out from `r[0]` to `r[1]`.
fn corbels(s: &mut Site, c: [f32; 2], r: [f32; 2], y: [f32; 2], n: usize) {
    if !s.full() {
        return;
    }
    for k in 0..n {
        let wall = Wall::round(c.into(), r[0] - 0.1, TAU * k as f32 / n as f32, s.lod);
        let part = s.m.part(CAST);
        wall.bar(part, [-0.16, 0.16], y, [0., r[1] - r[0] + 0.1]);
    }
}

/// Windows on a round wall of radius `r` at the `bearings` (half turns from `+x` toward `+z`).
fn ring_windows(s: &mut Site, c: [f32; 2], r: f32, ys: &[[f32; 2]], bearings: &[f32]) {
    for &b in bearings {
        let wall = Wall::round(c.into(), r, PI * b, s.lod);
        let side = slant_of(wall);
        windows(s, side, &[0.], 1.3, ys, TWO);
    }
}

/// The eastern tower with its red cone, open battlements round it.
fn scottish(s: &mut Site) {
    let c = SCOTTISH;
    let r = 4.8;
    s.turn(SANDSTONE, c, &[(r + 0.3, 0.), (r, 1.4), (r, 24.2)]);
    // The blind arches of cast stone over the terrace.
    s.turn(CAST, c, &[(r + 0.12, 6.), (r + 0.12, 11.6)]);
    s.turn(CAST, c, &[(r, 24.2), (5.8, 25.4)]);
    corbels(s, c, [r, 5.8], [23.2, 25.2], 26);
    s.turn(SANDSTONE, c, &[(5.8, 25.4), (5.8, 27.)]);
    merlons(s, c, [5.3, 5.8], [27., 28.4], 14);
    s.turn(SANDSTONE, c, &[(4.2, 27.), (4.2, 30.4)]);
    s.turn(CAST, c, &[(4.2, 30.4), (4.65, 30.9), (4.65, 31.5)]);
    merlons(s, c, [4.25, 4.65], [31.5, 32.4], 12);
    s.turn(TILES, c, &[(4.1, 31.5), (3.1, 34.), (0.1, 39.2)]);
    s.roundel(IRON, c, &[(0.1, 39.), (0.16, 39.5), (0., 40.6)]);
    if !s.near() {
        return;
    }
    for k in 0..7 {
        let wall = Wall::round(c.into(), r + 0.12, PI * (-0.2 + 0.19 * k as f32), s.lod);
        let o = Opening::new(0., 2.1, 6.6, 10.8, Head::Pointed);
        wall.frame(s.m.part(SANDSTONE), o, 0.22, 0.2);
        let side = slant_of(wall);
        window(s, side, 0., 1.5, [6.8, 8.9], TWO);
    }
    let round = [-0.2, 0.05, 0.3, 0.55, 0.8];
    ring_windows(s, c, r - 0.03, &[[13., 15.2], [18.4, 20.4]], &round);
    ring_windows(
        s,
        c,
        4.17,
        &[[28.2, 29.8]],
        &[0., 0.33, 0.66, 1., 1.33, 1.66],
    );
}

/// The western tower, which was never roofed.
fn norman(s: &mut Site) {
    let c = NORMAN;
    let r = 4.3;
    s.turn(SANDSTONE, c, &[(r + 0.4, 0.), (r, 2.), (r, 22.)]);
    s.turn(CAST, c, &[(r, 22.), (5.05, 23.2), (5.05, 23.6)]);
    corbels(s, c, [r, 5.05], [21.2, 23.], 24);
    s.turn(SANDSTONE, c, &[(5.05, 23.6), (5.05, 25.)]);
    merlons(s, c, [4.55, 5.05], [25., 26.9], 8);
    let y = [[3., 5.4], [8., 10.2], [13., 15.2], [18., 19.8]];
    ring_windows(s, c, r - 0.03, &y, &[0.62, 0.86, 1.1]);
}

/// The square tower over the doors.
fn square(s: &mut Site) {
    let [x0, x1, z0, z1] = SQUARE;
    mass(s, SANDSTONE, SQUARE, [5.2, 21.4]);
    let head = [x0 - 0.7, x1 + 0.7, z0 - 0.7, z1 + 0.7];
    let [x, z, w, d] = rect(head);
    s.loft(CAST, v(x, 21.4, z), v(x, 21.5, z), v2(w - 0.3, d - 0.3));
    mass(s, SANDSTONE, head, [21.5, 23.6]);
    crenel_round(
        s,
        [
            head[0] + 0.25,
            head[1] - 0.25,
            head[2] + 0.25,
            head[3] - 0.25,
        ],
        23.6,
    );
    crest(s, [x, head[2] + 0.25], 24.4, 1.9);
    if s.full() {
        for (wall, len) in Wall::sides(rect(SQUARE), s.lod) {
            for u in crate::world::facade::bays(len, 9) {
                wall.rib(s.m.part(CAST), [u - 0.17, u + 0.17], [20., 21.45], 0.65);
            }
        }
    }
    let side = north(s, z0);
    windows(
        s,
        side,
        &[-8.85],
        1.6,
        &[[8., 10.], [12., 13.8], [18.4, 20.]],
        TWO,
    );
    // The little balcony.
    side.rib(s, CAST, [-10.4, -7.3], [15.1, 16.5], 0.9);
    window(s, side, -8.85, 1.8, [16.6, 18.], TWO);
    for side in [west(s, x0), east(s, x1)] {
        windows(s, side, &[-8.4], 1.3, &[[16.6, 18.4]], TWO);
    }
}

/// The turret at the west wing's corner, with a crown of open arches and pinnacles.
fn crown(s: &mut Site) {
    let c = [-20.6, 23.3];
    let r = 1.9;
    s.turn(CAST, c, &[(0.5, 3.8), (r, 6.4)]);
    s.turn(SANDSTONE, c, &[(r, 6.4), (r, 17.4)]);
    s.turn(CAST, c, &[(r, 17.4), (r + 0.25, 17.8), (r + 0.25, 18.1)]);
    if !s.near() {
        s.turn(CAST, c, &[(r, 18.1), (r, 21.), (0.4, 22.6)]);
        return;
    }
    let n = 8;
    for k in 0..n {
        let p = Vec2::from(c) + radial(k, n) * (r - 0.05);
        s.block(CAST, [p.x, p.y, 0.42, 0.42], 18.1, 21.);
        let tip = [(0.24, 21.), (0.2, 21.4), (0., 22.8)];
        s.post(CAST, p, &tip, 4);
    }
    let shell = crate::interiors::Shell {
        outer: CAST,
        inner: CAST,
        edge: CAST,
    };
    for y in [[18.1, 18.7], [20.1, 20.8]] {
        crate::interiors::drum(
            &mut s.m,
            shell,
            c.into(),
            n,
            0.,
            [r - 0.3, r - 0.05],
            y,
            &[],
        );
    }
    ring_windows(
        s,
        c,
        r - 0.02,
        &[[7.2, 9.2], [11.6, 13.4], [15., 16.6]],
        &[0.3, 0.75],
    );
}
