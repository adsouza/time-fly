//! The stalls along the Mall: painters, printmakers, portrait artists and makers of jewellery and
//! crafts, who set up in front of the benches down both sides of the walk.
//!
//! The city's rules shape them: tables of up to 8 by 3 feet at the edge of the path, and none
//! within 50 feet of a monument, so the poets keep their own stretches clear.
use super::figures::{person, sitter};
use super::*;

const TABLE: Colour = [206, 202, 194];
const EASEL: Colour = [150, 112, 74];
const STEEL: Colour = [92, 96, 100];
const MAT: Colour = [240, 236, 226];
const FRAME: Colour = [46, 40, 38];
const VELVET: Colour = [38, 34, 46];
const GOLD: Colour = [212, 168, 72];
const SILVER: Colour = [196, 200, 206];
const CLOTHS: [Colour; 5] = [
    [58, 84, 128],
    [150, 52, 48],
    [58, 104, 82],
    [222, 214, 196],
    [106, 72, 120],
];
/// What the pictures show, from the sky down: a dusk, the park in fall, the skyline, a snowfall,
/// the Pond and a red abstract.
const PICTURES: [[Colour; 3]; 6] = [
    [[232, 158, 96], [120, 84, 116], [52, 56, 92]],
    [[156, 192, 212], [212, 128, 52], [120, 92, 52]],
    [[118, 164, 204], [88, 94, 108], [66, 118, 78]],
    [[188, 200, 212], [138, 142, 150], [236, 238, 240]],
    [[166, 202, 220], [74, 124, 72], [70, 118, 146]],
    [[196, 62, 50], [232, 188, 70], [44, 66, 118]],
];
const POTS: [Colour; 4] = [
    [164, 92, 62],
    [70, 122, 138],
    [214, 192, 150],
    [124, 82, 54],
];

/// The ground the stalls stand on: the walk's.
const Y: f32 = GROUND + 0.2;
/// How far apart the stalls are, along the walk.
const PITCH_M: f32 = 5.6;

/// Stalls down both `edges` of the walk, wherever `clear` has room along it.
pub(super) fn line(s: &mut Site, edges: [f32; 2], clear: &[[f32; 2]]) {
    for (side, (edge, yaw)) in edges.into_iter().zip([PI, 0.]).enumerate() {
        // The middle of the tables: a seller fits between them and the benches.
        let z = edge + if side == 0 { 1.9 } else { -1.9 };
        let mut k = 7 * side;
        for &[from, to] in clear {
            let n = ((to - from) / PITCH_M) as usize;
            for x in bays(to - from, n).map(|x| x + 0.5 * (from + to)) {
                k += 1;
                // Here and there a place is free.
                if k % 9 != 4 {
                    let x = x + 0.5 * ((k * 5 % 7) as f32 / 3. - 1.);
                    s.placed(Vec2::new(x, z), yaw, |s| stall(s, k));
                }
            }
        }
    }
}

/// One stall, whose customers stand on its `-z` side.
fn stall(s: &mut Site, k: usize) {
    match k % 5 {
        0 | 3 => prints(s, k),
        1 => paintings(s, k),
        2 => jewellery(s, k),
        _ if k.is_multiple_of(2) => portraits(s, k),
        _ => crafts(s, k),
    }
    let dress = [
        [[70, 96, 132], [58, 62, 78]],
        [[168, 74, 60], [62, 58, 56]],
        [[92, 120, 84], [84, 90, 110]],
        [[210, 178, 88], [58, 62, 78]],
    ];
    if s.near() && (k % 5 != 4 || k % 2 == 1) {
        let seller = Vec2::new(0.9 - 0.3 * (k % 4) as f32, 0.95);
        person(s, seller, Y, 0.5 * PI, dress[k % 4]);
    }
    if s.near() && k.is_multiple_of(4) {
        let looking = Vec2::new(-0.6 + 0.25 * (k % 5) as f32, -1.2);
        person(s, looking, Y, -0.5 * PI, dress[(k / 4 + 1) % 4]);
    }
}

/// A folding table `long` under a cloth, and the height of its top.
fn table(s: &mut Site, c: Colour, long: f32) -> f32 {
    let top = Y + 0.76;
    s.block(c, [0., 0., long, 0.8], Y + 0.12, top);
    s.block(TABLE, [0., 0., long - 0.1, 0.7], Y, Y + 0.12);
    top
}

/// Picture `n`, `wide` and `high`, with its foot at `foot`: it faces the walk.
fn picture(s: &mut Site, n: usize, foot: Vec3, [wide, high]: [f32; 2], edge: Colour) {
    let Vec3 { x, y, z } = foot;
    s.block(edge, [x, z, wide, 0.04], y, y + high);
    let [sky, middle, ground] = PICTURES[n % PICTURES.len()];
    let rim = 0.12 * wide.min(high);
    let (w, lo, hi) = (wide - 2. * rim, y + rim, y + high - rim);
    let at = |v: f32| lo + v * (hi - lo);
    // Paint only shows from the front.
    let paint = |s: &mut Site, c: Colour, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], out: f32| {
        let corner = |u: f32, v: f32| Vec3::new(x + u * w, at(v), z - out);
        let ring = [
            corner(u0, v0),
            corner(u1, v0),
            corner(u1, v1),
            corner(u0, v1),
        ];
        face(s.m.part(c), &ring, Vec3::NEG_Z);
    };
    let across = [-0.5, 0.5];
    paint(s, sky, across, [0.5, 1.], 0.03);
    paint(s, middle, across, [0.28, 0.5], 0.03);
    paint(s, ground, across, [0., 0.28], 0.03);
    if !s.near() {
        return;
    }
    // Towers, or treetops, against the sky.
    for (u, up) in [(-0.3, 0.68), (-0.08, 0.8), (0.18, 0.62), (0.34, 0.74)] {
        paint(s, middle, [u - 0.065, u + 0.065], [0.5, up], 0.04);
    }
}

/// Matted prints in boxes on the table, and more on a wire screen beside it.
fn prints(s: &mut Site, k: usize) {
    let top = table(s, CLOTHS[k % 5], 1.9);
    for (i, x) in bays(1.8, 3).enumerate() {
        s.block(EASEL, [x, 0., 0.5, 0.6], top, top + 0.1);
        for (j, z) in [-0.18, 0.02, 0.22].into_iter().enumerate() {
            if j == 0 || s.near() {
                let foot = Vec3::new(x, top + 0.04, z);
                picture(s, k + i + 2 * j, foot, [0.44, 0.34 + 0.06 * j as f32], MAT);
            }
        }
    }
    screen(s, 1.75, k, MAT);
}

/// A wire screen `x` along from the middle of the stall, hung with pictures in mats or frames.
fn screen(s: &mut Site, x: f32, k: usize, edge: Colour) {
    let (wide, high) = (1.2, 1.85);
    for u in [-0.5, 0.5] {
        s.block(STEEL, [x + u * wide, 0.1, 0.04, 0.5], Y, Y + 0.05);
        s.rod(
            STEEL,
            Vec3::new(x + u * wide, Y, 0.1),
            Vec3::new(x + u * wide, Y + high, 0.1),
            0.02,
        );
    }
    if s.full() {
        for i in 0..7 {
            let y = Y + 0.3 + 0.25 * i as f32;
            s.block(STEEL, [x, 0.1, wide, 0.012], y, y + 0.012);
        }
    }
    for (i, u) in [-0.29, 0.29].into_iter().enumerate() {
        for (j, y) in [0.42, 1.12].into_iter().enumerate() {
            let foot = Vec3::new(x + u, Y + y, 0.07);
            picture(s, k + 3 * i + j, foot, [0.52, 0.62], edge);
        }
    }
}

/// Canvases on easels, the largest in the middle, and small ones along the ground.
fn paintings(s: &mut Site, k: usize) {
    for (i, (x, size)) in [(-1.2, [0.8, 0.6]), (0., [1.1, 0.8]), (1.2, [0.7, 0.9])]
        .into_iter()
        .enumerate()
    {
        for u in [-0.28, 0.28] {
            let head = Vec3::new(x + 0.3 * u, Y + 1.75, 0.06);
            s.rod(EASEL, Vec3::new(x + u, Y, -0.1), head, 0.022);
        }
        let back = Vec3::new(x, Y + 1.7, 0.06);
        s.rod(EASEL, Vec3::new(x, Y, 0.5), back, 0.022);
        s.block(EASEL, [x, -0.06, 0.6, 0.1], Y + 0.72, Y + 0.76);
        let foot = Vec3::new(x, Y + 0.76, -0.04);
        picture(s, k + i, foot, size, [FRAME, GOLD][(k + i) % 2]);
        if s.near() {
            let low = Vec3::new(x + 0.35, Y, -0.35);
            picture(s, k + i + 3, low, [0.5, 0.4], MAT);
        }
    }
}

/// Rings and chains on dark velvet, under an umbrella.
fn jewellery(s: &mut Site, k: usize) {
    let top = table(s, VELVET, 2.2);
    let metal = [GOLD, SILVER][k % 2];
    for x in bays(2., 4) {
        s.block(CLOTHS[3], [x, -0.12, 0.38, 0.4], top, top + 0.03);
        if s.full() {
            for (i, u) in bays(0.34, 4).enumerate() {
                for v in bays(0.34, 3) {
                    let c = if i == k % 4 { POTS[1] } else { metal };
                    let ring = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[a, b]| {
                        Vec3::new(x + u + 0.02 * a, top + 0.045, v - 0.12 + 0.02 * b)
                    });
                    face(s.m.part(c), &ring, Vec3::Y);
                }
            }
        }
    }
    if s.near() {
        // Necklaces on their stands.
        for x in [-0.8, -0.3, 0.3, 0.8] {
            let bust = [
                (0.1, top),
                (0.12, top + 0.12),
                (0.05, top + 0.24),
                (0., top + 0.3),
            ];
            s.roundel(VELVET, [x, 0.26], &bust);
            s.block(metal, [x, 0.13, 0.1, 0.02], top + 0.1, top + 0.13);
        }
    }
    umbrella(s, k);
}

/// Bowls, vases and carved figures.
fn crafts(s: &mut Site, k: usize) {
    let top = table(s, CLOTHS[(k + 2) % 5], 2.2);
    for (i, x) in bays(2.1, 6).enumerate() {
        let c = POTS[(i + k) % 4];
        let r = 0.1 + 0.02 * (i % 3) as f32;
        let bowl = [(0.5 * r, top), (r, top + 0.1), (0.8 * r, top + 0.12)];
        let vase = [
            (0.6 * r, top),
            (0.9 * r, top + 0.14),
            (0.3 * r, top + 0.28),
            (0.45 * r, top + 0.34),
            (0., top + 0.34),
        ];
        s.roundel(c, [x, 0.18], &vase);
        if s.near() {
            s.roundel(POTS[(i + k + 1) % 4], [x + 0.05, -0.18], &bowl);
        }
    }
    umbrella(s, k + 1);
}

/// An artist draws someone on a folding stool; samples hang on a screen beside them.
fn portraits(s: &mut Site, k: usize) {
    for (x, way, dress) in [
        (-0.9, 0., [[60, 60, 68], [58, 62, 78]]),
        (0.7, PI, [[204, 120, 128], [84, 90, 110]]),
    ] {
        s.block(CLOTHS[0], [x, 0., 0.4, 0.4], Y + 0.4, Y + 0.45);
        for u in [-0.16, 0.16] {
            s.block(STEEL, [x + u, 0., 0.03, 0.36], Y, Y + 0.4);
        }
        sitter(s, Vec2::new(x, 0.), Y, way, dress);
    }
    let foot = Vec2::new(-0.25, 0.);
    for (x, z) in [(-0.12, -0.25), (-0.12, 0.25), (0.35, 0.)] {
        s.rod(
            EASEL,
            point(foot + Vec2::new(x, z), Y),
            point(foot + Vec2::new(0.05, 0.), Y + 1.35),
            0.02,
        );
    }
    s.block(MAT, [foot.x - 0.05, 0., 0.03, 0.5], Y + 0.75, Y + 1.3);
    screen(s, 1.9, k, FRAME);
}

/// An umbrella on a pole behind the table.
fn umbrella(s: &mut Site, k: usize) {
    let at = [-0.95, 0.5];
    s.beam(
        TABLE,
        Vec3::new(at[0], Y, at[1]),
        Vec3::new(at[0], Y + 2.3, at[1]),
        0.025,
    );
    let c = CLOTHS[(k / 2 + 1) % 5];
    let shade = [
        (0.03, Y + 2.3),
        (1.25, Y + 1.98),
        (1.25, Y + 2.02),
        (0.6, Y + 2.3),
        (0., Y + 2.45),
    ];
    s.turn(c, at, &shade);
}
