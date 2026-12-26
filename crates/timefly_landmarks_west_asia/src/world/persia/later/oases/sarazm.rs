//! Sarazm, where the land begins: farmers, herders and coppersmiths built a town on the Zarafshan
//! 5,500 years ago, and traded shells, tin and turquoise from the Indus to the steppe. Its walls of
//! mud lie under big metal roofs now.
use super::*;

/// The middles of the two diggings, each under a roof of its own.
const WEST: Vec2 = Vec2::new(-25.6, 0.);
const EAST: Vec2 = Vec2::new(25.6, 0.);

pub(super) fn town(s: &mut Site) {
    s.block(LOESS, [0., 0., 92., 50.], 0., LOW);
    match s.phase {
        Some("town") => s.with_finish(Finish::Plaster, lived),
        Some("left") => plan(s, [0.9, 2.6]),
        _ => {
            for p in [WEST, EAST] {
                s.block(EARTH, [p.x, p.y, 29., 28.], 0., LOW + 0.05);
            }
            plan(s, [1., 1.7]);
            shelter(s, WEST);
            shelter(s, EAST);
        }
    }
}

/// The rooms of the two buildings: `[x, z, l, w]` about the middle of each.
const PALACE: [[f32; 4]; 7] = [
    [-5.4, -4.6, 6., 7.4],
    [0.6, -4.6, 6., 7.4],
    [6., -4.6, 5., 7.4],
    [-5.4, 3.6, 6., 9.],
    [2.9, 3.6, 10.6, 9.],
    [-10.6, 0., 4.4, 16.6],
    [10.6, 0., 4., 16.6],
];
const HOUSES: [[f32; 4]; 5] = [
    [-8.6, -7.6, 8., 7.],
    [-0.6, -8.6, 8., 5.],
    [8.6, -7.6, 8., 7.],
    [-9.6, 7.4, 6.4, 8.],
    [9.8, 7.6, 5.4, 8.],
];

fn lived(s: &mut Site) {
    for (i, [x, z, l, w]) in PALACE.into_iter().enumerate() {
        let h = if i < 5 { 4.6 } else { 3.6 };
        s.block(ADOBE, [WEST.x + x, z, l + 0.4, w + 0.4], 0., h);
        s.block(PLASTER, [WEST.x + x, z, l - 0.8, w - 0.8], h, h + 0.12);
    }
    s.block([150, 74, 50], [WEST.x, -0.2, 17.6, 17.4], 0., 1.3);
    for x in [-6., 0.4, 6.] {
        s.block(NIGHT, [WEST.x + x, 8.36, 1.1, 0.3], LOW, 2.7);
    }
    for (i, [x, z, l, w]) in HOUSES.into_iter().enumerate() {
        let h = 2.8 + 0.7 * spread(i * 5);
        s.block(ADOBE, [EAST.x + x, z, l, w], 0., h);
        s.block(TIMBER, [EAST.x + x, z, l + 0.5, w + 0.5], h, h + 0.2);
        let front = if z < 0. { z + 0.5 * w } else { z - 0.5 * w };
        s.block(NIGHT, [EAST.x + x, front, 1., 0.3], LOW, 2.3);
    }
    altar(s, 1.9);
    // A kiln, jars, and a pen of woven branches.
    let p = Vec2::new(0., 14.);
    s.post(
        [150, 104, 74],
        p,
        &[(1.7, 0.), (1.8, 1.4), (0.6, 2.8)],
        s.steps(12, 8, 5),
    );
    for i in 0..s.steps(10, 6, 0) {
        let q = Vec2::new(-4. + 1.1 * spread(i * 3), 9. + 0.9 * i as f32);
        s.post([176, 112, 76], q, &[(0.25, 0.), (0.42, 1.), (0.2, 1.4)], 6);
    }
    for i in 0..s.steps(16, 10, 6) {
        let n = s.steps(16, 10, 6);
        let q = Vec2::new(4., -17.) + radial(i, n) * 5.;
        s.block(TIMBER, [q.x, q.y, 0.24, 0.24], 0., 1.8);
    }
}

/// Two rings of mud, one inside the other, with a hearth in the middle: a picture of the sun.
fn altar(s: &mut Site, h: f32) {
    let p = EAST + Vec2::new(0.4, 2.4);
    s.ring(ADOBE, p, [3.2, 3.9], 0., h);
    s.ring(ADOBE, p, [1.6, 2.2], 0., 0.8 * h);
    s.post(
        [112, 66, 46],
        p,
        &[(0.7, 0.), (0.7, LOW + 0.3)],
        s.steps(12, 8, 6),
    );
}

fn plan(s: &mut Site, high: [f32; 2]) {
    for (i, [x, z, l, w]) in PALACE.into_iter().enumerate() {
        worn_room(
            s,
            ADOBE,
            [WEST.x + x, z, l + 0.4, w + 0.4],
            0.8,
            high,
            i * 11,
        );
    }
    for (i, [x, z, l, w]) in HOUSES.into_iter().enumerate() {
        worn_room(s, ADOBE, [EAST.x + x, z, l, w], 0.8, high, 90 + i * 11);
    }
    altar(s, high[1]);
}

/// A roof of metal sheets on posts.
fn shelter(s: &mut Site, p: Vec2) {
    let (l, w) = (31.4, 30.);
    for i in 0..5 {
        for side in [-1., 1.] {
            let q = Vec2::new(p.x + 7.4 * (i as f32 - 2.), p.y + side * 14.4);
            s.block(METAL, [q.x, q.y, 0.3, 0.3], 0., 5.4);
        }
        let x = p.x + 7.4 * (i as f32 - 2.);
        for side in [-1., 1.] {
            let (a, b) = (Vec3::new(x, 5.3, side * 14.6), Vec3::new(x, 7.9, 0.));
            s.beam(METAL, a, b, 0.12);
        }
    }
    let rows = s.steps(8, 4, 1);
    s.shell([164, 172, 172], rows, 2, |u, v| {
        let z = w * (v - 0.5);
        Vec3::new(p.x + l * (u - 0.5), 8.2 - 0.18 * z.abs(), z)
    });
}
