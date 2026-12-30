//! The exhibition hall that curves behind the rotunda, a third of a kilometre long. The fly can't
//! go in.
use super::order::urn;
use super::*;
use crate::world::facade::{Head, Opening, Wall};

const EAVES: f32 = 12.3;
const RIDGE: f32 = 17.2;
const ROOF: Colour = [138, 132, 122];

/// The side away from the lagoon, from its south end to its north, and the side toward it, from
/// its north end to its south.
const OUTER: [[f32; 2]; 25] = [
    [-0.5, 125.8],
    [-14.4, 131.4],
    [-28.5, 125.],
    [-42.8, 115.8],
    [-52.6, 107.9],
    [-61.8, 99.4],
    [-68.2, 92.6],
    [-74.1, 85.2],
    [-79.7, 77.5],
    [-85.4, 68.5],
    [-90.3, 60.],
    [-94.9, 50.3],
    [-98.5, 41.1],
    [-101.7, 30.],
    [-104.2, 19.9],
    [-106.1, 9.],
    [-107.3, -11.6],
    [-106.7, -22.3],
    [-105.7, -33.4],
    [-103.8, -42.8],
    [-101.1, -53.2],
    [-96.6, -67.2],
    [-88., -86.1],
    [-78.2, -103.2],
    [-70., -112.3],
];
const NORTH_END: [[f32; 2]; 3] = [[-47.7, -134.], [-28.2, -109.8], [-20.9, -101.5]];
const LAKE_SIDE: [[f32; 2]; 22] = [
    [-28.6, -95.8],
    [-41.7, -80.5],
    [-48., -70.8],
    [-53.1, -61.3],
    [-57.1, -52.],
    [-60.1, -45.],
    [-62.3, -36.4],
    [-64., -24.2],
    [-64.7, -13.1],
    [-64.6, -4.3],
    [-63.3, 5.6],
    [-61.7, 14.7],
    [-59., 24.6],
    [-55.9, 32.9],
    [-51.7, 42.1],
    [-47., 50.2],
    [-41.4, 58.],
    [-37.7, 62.9],
    [-29.7, 71.6],
    [-24., 76.9],
    [-16., 83.],
    [1.5, 92.7],
];
/// The raised roof along its middle: the lake's side of it from the north, then the other.
const LANTERN: [[f32; 2]; 30] = [
    [-38.8, -108.4],
    [-45.5, -101.6],
    [-55.4, -90.1],
    [-63.9, -76.3],
    [-72.3, -60.],
    [-78.6, -43.9],
    [-82.8, -26.],
    [-82.9, -10.9],
    [-81.8, 5.8],
    [-78.8, 20.5],
    [-74.7, 34.4],
    [-68.4, 49.1],
    [-60.5, 63.],
    [-52.7, 73.4],
    [-42.8, 84.1],
    [-32.9, 92.8],
    [-24.1, 99.3],
    [-14.4, 105.3],
    [-7., 108.9],
    [-10.4, 116.4],
    [-26., 108.3],
    [-47., 92.7],
    [-65.2, 72.9],
    [-79.3, 48.],
    [-87.6, 20.],
    [-89.5, -9.],
    [-86.2, -43.],
    [-73.5, -76.],
    [-56., -101.5],
    [-43.6, -113.8],
];
/// The towers at its two ends, each with a deep porch toward the road.
const TOWERS: [[[f32; 2]; 4]; 2] = [
    [
        [-56., -126.7],
        [-47.7, -134.],
        [-20.9, -101.5],
        [-28.6, -95.2],
    ],
    [[-14.4, 131.4], [-4.7, 135.5], [11.3, 96.1], [1.8, 92.1]],
];

fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&p| p.into()).collect()
}

pub(super) fn draw(s: &mut Site, paint: &Paint) {
    let outline = [
        line(&OUTER[1..]),
        line(&NORTH_END),
        line(&LAKE_SIDE),
        vec![v2(-0.9, 98.3)],
    ]
    .concat();
    s.polygon(paint.wall, &outline, 0., up(EAVES));
    let lantern = line(&LANTERN);
    s.polygon(paint.wall, &lantern, up(EAVES), up(RIDGE));
    for (ring, y) in [(&outline, EAVES), (&lantern, RIDGE)] {
        let b = s.m.part(ROOF);
        crate::parts::prism(b, &grown(ring, -0.6), up(y), up(y) + 0.08, false);
    }
    courses(
        s,
        paint.trim,
        &lantern,
        &[[0.3, up(RIDGE) - 0.5, up(RIDGE) + 0.02]],
    );
    for tower in TOWERS {
        let ring = line(&tower);
        s.polygon(paint.wall, &ring, 0., up(RIDGE));
        courses(
            s,
            paint.trim,
            &ring,
            &[
                [0.25, FLOOR, up(1.)],
                [0.3, up(EAVES) - 0.5, up(EAVES)],
                [0.5, up(RIDGE) - 0.7, up(RIDGE) + 0.02],
            ],
        );
        if s.near() {
            gate(s, paint, &ring);
        }
    }
    let middle = v2(12., -4.);
    side(s, paint, &line(&OUTER[1..]), middle, false);
    side(s, paint, &line(&LAKE_SIDE), middle, true);
    if paint.age > Age::Ruin {
        redwoods(s, paint);
    } else if s.near() {
        pergola(s, paint);
    }
}

/// The redwoods and cypresses along the wall toward the lagoon: where each stands, and how tall
/// it was in 2023.
const REDWOODS: [[f32; 3]; 22] = [
    [-17.9, -98.9, 24.4],
    [-23.4, -93.9, 24.8],
    [-31.9, -85.1, 28.9],
    [-45.6, -67.1, 28.],
    [-50.9, -55.1, 30.3],
    [-54.6, -44.4, 15.7],
    [-57.6, -37.4, 25.7],
    [-58.9, -32.4, 26.7],
    [-60.6, -22.6, 14.],
    [-60.9, -13.6, 11.],
    [-55.4, 21.9, 21.2],
    [-50.9, 30.9, 16.4],
    [-47.1, 40.9, 20.5],
    [-44.1, 45.6, 20.4],
    [-39.4, 54.6, 17.2],
    [-22.9, 59.9, 11.5],
    [-33.9, 61.6, 16.4],
    [-26.6, 69.4, 15.8],
    [-18.9, 76.1, 14.2],
    [-7.9, 82.6, 20.6],
    [-2.4, 86.4, 17.6],
    [3.1, 88.4, 14.3],
];

/// The trees planted in 1968, as tall as they had grown.
fn redwoods(s: &mut Site, paint: &Paint) {
    let grown = match paint.age {
        Age::Now => 1.,
        Age::Whole => 0.62,
        _ => 0.25,
    };
    let n = s.steps(9, 6, 4);
    for (k, [x, z, tall]) in REDWOODS.into_iter().enumerate() {
        let (h, at) = (tall * grown, v2(x, z));
        s.block([98, 66, 50], [x, z, 0.03 * h, 0.03 * h], 0., 0.3 * h);
        let wide = h * (0.13 + 0.02 * (k * 5 % 4) as f32);
        let tiers = s.steps(6, 3, 1);
        for i in 0..tiers {
            let share = |i: f32| i / tiers as f32;
            let foot = h * (0.12 + 0.86 * share(i as f32));
            let top = (h * (0.12 + 0.86 * share(i as f32 + 1.9))).min(h);
            let r = wide * (1. - 0.88 * share(i as f32).powf(1.3));
            let line = [(0.2 * r, foot + 0.02 * h), (r, foot), (0., top)];
            let b = s.m.part([48, 74, 46]);
            crate::parts::lathe_sides(b, at, &line, n, k as f32 + i as f32 * 0.4);
        }
        s.m.collide(v(x, 0.45 * h, z), v(0.9 * wide, 0.7 * h, 0.9 * wide));
    }
}

/// The dressing of a long side: pilasters under a cornice, doors on the road's side and, on the
/// lagoon's, blind walls that the redwoods stand before.
fn side(s: &mut Site, paint: &Paint, way: &[Vec2], middle: Vec2, lake: bool) {
    for (i, w) in way.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let mut out = (q - p).normalize().perp();
        if (out.dot(middle - p) > 0.) != lake {
            out = -out;
        }
        let long = p.distance(q);
        let wall = Wall {
            at: (p + q) / 2.,
            out,
            lod: s.lod,
        };
        let b = s.m.part(paint.trim);
        let half = long / 2.;
        wall.rib(b, [-half, half], [up(EAVES) - 0.7, up(EAVES) + 0.02], 0.4);
        if !s.near() {
            continue;
        }
        let b = s.m.part(paint.trim);
        wall.rib(b, [-half, half], [FLOOR, up(1.)], 0.2);
        for u in [-half + 0.5, 0.] {
            wall.rib(b, [u - 0.45, u + 0.45], [up(1.), up(EAVES) - 0.7], 0.22);
        }
        if !lake && i % 3 == 1 {
            let door = Opening::new(half / 2., 3.6, FLOOR, up(5.2), Head::Flat);
            wall.pane(s.m.part([92, 66, 46]), door, 0.04);
            wall.frame(s.m.part(paint.trim), door, 0.4, 0.16);
        }
        if s.full() {
            let b = s.m.part(paint.trim);
            for u in [-half / 2. + 0.2, half / 2.] {
                let high = if !lake && i % 3 == 1 { 6.4 } else { 2.2 };
                let w = (half / 2. - 1.2).max(0.6);
                wall.rib(b, [u - w, u + w], [up(high), up(10.6)], 0.03);
            }
        }
    }
}

/// The three tall doorways in a tower's end.
fn gate(s: &mut Site, paint: &Paint, ring: &[Vec2]) {
    let middle = ring.iter().sum::<Vec2>() / 4.;
    for (p, q) in [(ring[1], ring[2]), (ring[0], ring[1])] {
        let mut out = (q - p).normalize().perp();
        if out.dot(p - middle) < 0. {
            out = -out;
        }
        let long = p.distance(q);
        let wall = Wall {
            at: (p + q) / 2.,
            out,
            lod: s.lod,
        };
        let n = if long > 20. { 3 } else { 1 };
        for u in crate::world::facade::bays(long * 0.72, n) {
            let o = Opening::new(u, 4.4, FLOOR, up(10.4), Head::Round);
            wall.pane(s.m.part([70, 58, 48]), o, 0.05);
            wall.frame(s.m.part(paint.trim), o, 0.6, 0.2);
        }
        let b = s.m.part(paint.trim);
        for u in [-long / 2. + 0.7, long / 2. - 0.7] {
            wall.rib(b, [u - 0.6, u + 0.6], [up(1.), up(RIDGE) - 0.7], 0.25);
        }
    }
}

/// The fair's pergola along the wall toward the lagoon: posts, beams to the wall, and urns.
fn pergola(s: &mut Site, paint: &Paint) {
    let way = line(&LAKE_SIDE);
    let mut k = 0;
    for w in way.windows(2) {
        let out = (w[1] - w[0]).normalize().perp();
        let out = if out.dot(v2(12., -4.) - w[0]) < 0. {
            -out
        } else {
            out
        };
        let n = (w[0].distance(w[1]) / 5.).round().max(1.) as usize;
        for i in 0..n {
            k += 1;
            if paint.lost(k) {
                continue;
            }
            let foot = w[0].lerp(w[1], (i as f32 + 0.5) / n as f32);
            let at = foot + out * 4.;
            s.placed(at, out.to_angle(), |s| {
                s.block(paint.wall, [0., 0., 0.9, 0.9], 0., up(5.4));
                s.block(paint.trim, [-1.8, 0., 4.6, 0.5], up(5.4), up(5.9));
                urn(s, paint.trim, v2(0.2, 0.), 0.45, up(5.9), 1.5);
            });
        }
    }
}
