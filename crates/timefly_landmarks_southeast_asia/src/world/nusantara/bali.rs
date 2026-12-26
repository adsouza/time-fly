//! Pura Taman Ayun, the water temple of the kings of Mengwi on Bali: a walled court ringed by a
//! moat, with towers of thatch up to eleven roofs high. `+x` runs north, toward the mountains.
use super::*;

const BRICK: Colour = [176, 104, 76];
const CARVED: Colour = [168, 160, 144];
const THATCH: Colour = [66, 58, 52];
const COURT: [f32; 2] = [82., 30.];

/// The towers along the north and east sides: where each stands, how many roofs it has and how
/// wide its base is. The surveyed outlines give the places and widths, the roofs are a guess.
const TOWERS: [([f32; 2], usize, f32); 10] = [
    ([26., 9.], 11, 3.6),
    ([20.5, 9.], 11, 3.4),
    ([14.5, 9.], 9, 3.2),
    ([9.5, 9.], 9, 3.2),
    ([4.5, 9.], 7, 3.),
    ([-0.5, 9.], 7, 3.),
    ([-5.5, 9.], 5, 2.8),
    ([-10.5, 9.], 3, 2.8),
    ([32., 3.], 5, 3.),
    ([32., -4.], 3, 3.),
];

pub(super) fn water_temple(s: &mut Site) {
    let first = s.phase == Some("first");
    let [l, w] = COURT;
    // The moat: water between the court and the park, a curb on both sides.
    s.block(TURF, [0., 0., 104., 50.], 0., LOW);
    let outer = [0., 0., l + 10., w + 10.];
    let ring = [
        [0., 0.5 * w + 2.4, l + 9., 3.6],
        [0., -0.5 * w - 2.4, l + 9., 3.6],
        [0.5 * l + 2.4, 0., 3.6, w + 1.2],
        [-0.5 * l - 2.4, 0., 3.6, w + 1.2],
    ];
    s.slab_round(STONE, outer, &[[0., 0., l + 9., w + 9.]], 0.3, 1.1);
    for at in ring {
        s.block(WATER, at, 0.3, 0.8);
    }
    let court = if first { TURF } else { PATH };
    s.block(court, [0., 0., l, w], 0.2, 1.2);
    s.block(TURF, [2., -2., l - 18., w - 14.], 0.4, 1.26);
    // The wall is low, so that people outside can watch.
    for (at, long) in [
        ([0., 0.5 * w - 0.4], true),
        ([0., 0.4 - 0.5 * w], true),
        ([0.5 * l - 0.4, 0.], false),
    ] {
        let size = if long { [l, 0.7] } else { [0.7, w] };
        s.block(BRICK, [at[0], at[1], size[0], size[1]], 0.8, 2.5);
        s.block(
            CARVED,
            [at[0], at[1], size[0] + 0.2, size[1] + 0.2],
            2.5,
            2.8,
        );
    }
    for side in [-1., 1.] {
        let z = side * (0.25 * w + 1.4);
        s.block(BRICK, [0.4 - 0.5 * l, z, 0.7, 0.5 * w - 2.8], 0.8, 2.5);
        s.block(CARVED, [0.4 - 0.5 * l, z, 0.9, 0.5 * w - 2.8], 2.5, 2.8);
    }
    gateway(s, 0.4 - 0.5 * l);
    let some = if first { 5 } else { TOWERS.len() };
    for ([x, z], roofs, base) in TOWERS.into_iter().take(some) {
        meru(s, Vec2::new(x, z), roofs, base);
    }
    pavilions(s, first);
    for i in 0..s.steps(16, 12, 6) {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(-48. + 6.1 * i as f32, side * (22.6 + 1. * spread(i)));
        s.tree(p, 0.4, if i == 0 { 11. } else { 5. + 5. * spread(i * 3) });
    }
}

/// The tall roofed gate that opens only for festivals, with a causeway before it.
fn gateway(s: &mut Site, x: f32) {
    s.block(PATH, [x - 4.4, 0., 8., 4.], 0.3, 1.2);
    s.block(PATH, [x - 8., 0., 6., 6.], 0.3, 1.2);
    for z in [-1.9, 1.9] {
        s.stepped(BRICK, [x, z, 3., 2.6], [1.2, 7.4], 4, [1.6, 1.4]);
    }
    s.block(CARVED, [x, 0., 2.4, 5.4], 4.4, 5.2);
    for i in 0..5 {
        let k = i as f32;
        let y = 5.2 + 1.5 * k;
        let size = 5.4 - 0.95 * k;
        s.block(CARVED, [x, 0., 0.5 * size, size], y, y + 0.4);
        s.taper(
            BRICK,
            [x, 0., 0.44 * size, 0.86 * size],
            y + 0.4,
            y + 1.5,
            [0.34 * size, 0.7 * size],
        );
    }
    s.post(
        CARVED,
        Vec2::new(x, 0.),
        &[(0.5, 12.7), (0.3, 13.6), (0., 14.6)],
        8,
    );
    // A door of gilded wood between two guardians.
    s.block(GILT, [x - 0.4, 0., 0.3, 1.2], 1.2, 4.4);
    for z in [-3.6, 3.6] {
        s.stepped(CARVED, [x - 2.4, z, 1.2, 1.2], [1.2, 3.4], 3, [0.5, 0.5]);
    }
    // Split gates on the way in.
    for z in [-1.7, 1.7] {
        s.stepped(BRICK, [x - 8., z, 1.8, 1.8], [1.2, 6.4], 5, [0.7, 0.5]);
    }
}

const GILT: Colour = [204, 160, 70];

/// A tower of black palm thatch: a stone foot, a small wooden room and its roofs, each smaller
/// than the one below.
fn meru(s: &mut Site, p: Vec2, roofs: usize, base: f32) {
    s.stepped(
        CARVED,
        [p.x, p.y, base, base],
        [1.2, 3.],
        3,
        [0.76 * base, 0.76 * base],
    );
    s.block(GILT, [p.x, p.y, 0.5 * base, 0.5 * base], 3., 4.8);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let q = p + Vec2::new(sx, sz) * 0.34 * base;
            s.block(TIMBER, [q.x, q.y, 0.2, 0.2], 3., 4.8);
        }
    }
    let step = 1.18;
    for i in 0..roofs {
        let k = i as f32 / 11.;
        let wide = base * (1.16 - 0.72 * k);
        let y = 4.6 + step * i as f32;
        s.taper(
            THATCH,
            [p.x, p.y, wide, wide],
            y,
            y + 0.92,
            [0.5 * wide, 0.5 * wide],
        );
        s.block(
            TIMBER,
            [p.x, p.y, 0.36 * wide, 0.36 * wide],
            y + 0.8,
            y + step + 0.1,
        );
    }
    let top = 4.6 + step * roofs as f32;
    s.post(
        CARVED,
        p,
        &[(0.3, top - 0.3), (0.2, top + 0.2), (0., top + 0.7)],
        s.steps(8, 6, 4),
    );
}

fn pavilions(s: &mut Site, first: bool) {
    let spots = [
        ([-26., -8., 9., 5.], 3.4),
        ([-14., -9., 6., 5.], 3.2),
        ([-3., -9., 7., 5.], 3.2),
        ([10., -9., 5., 5.], 3.4),
        ([21., -9., 9., 5.], 3.6),
        ([-28., 8., 7., 5.], 3.2),
    ];
    for (i, (at, h)) in spots.into_iter().enumerate() {
        if first && i % 2 == 1 {
            continue;
        }
        let [x, z, l, w] = at;
        s.block(CARVED, [x, z, l, w], 1., 2.);
        for k in 0..6 {
            let q = [
                x + (0.5 * l - 0.5) * ((k % 3) as f32 - 1.),
                z + (0.5 * w - 0.5) * if k < 3 { 1. } else { -1. },
            ];
            s.block(TIMBER, [q[0], q[1], 0.22, 0.22], 2., 2. + h - 0.8);
        }
        s.four_slopes(THATCH, [x, z, l + 1.4, w + 1.4], 1.4 + h, 2.6);
    }
}
