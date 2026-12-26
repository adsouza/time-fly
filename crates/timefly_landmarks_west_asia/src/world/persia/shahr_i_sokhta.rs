//! Shahr-i Sokhta, the burnt city: a quarter of a Bronze Age town in the desert by the Helmand,
//! round the large building whose fire gave it the name.
use super::*;

const CHAR: Colour = [96, 78, 62];

/// Blocks of houses, `[x, z, l, w]`, along crooked lanes, and how high.
const HOUSES: [([f32; 4], f32); 20] = [
    ([-34., -26., 14., 12.], 3.2),
    ([-18., -27., 13., 11.], 3.),
    ([-2., -29., 15., 9.], 3.4),
    ([15., -28., 12., 12.], 3.1),
    ([31., -26., 13., 13.], 3.3),
    ([-37., -9., 11., 16.], 3.),
    ([-39., 9., 10., 14.], 3.3),
    ([-36., 26., 14., 13.], 3.1),
    ([-20., 29., 12., 10.], 3.4),
    ([-5., 30., 13., 9.], 3.),
    ([10., 29., 12., 12.], 3.3),
    ([26., 28., 13., 13.], 3.1),
    ([39., 12., 9., 14.], 3.),
    ([39., -7., 9., 16.], 3.4),
    ([-24., -11., 9., 13.], 3.1),
    ([-25., 8., 10., 15.], 3.2),
    ([26., 11., 11., 12.], 3.2),
    ([25., -8., 10., 17.], 3.),
    ([-10., 17., 13., 7.], 2.9),
    ([9., 16.5, 14., 7.], 3.1),
];
/// The large building: thick walls, a long hall and small square rooms.
const BIG: [f32; 4] = [0., -4., 32., 24.];

pub(super) fn town(s: &mut Site) {
    s.block(EARTH, [0., 0., 98., 80.], 0., 0.6);
    let state = match s.phase {
        Some("town") => 2,
        Some("burnt") => 1,
        _ => 0,
    };
    s.with_finish(Finish::Plaster, |s| {
        for (i, (at, h)) in HOUSES.into_iter().enumerate() {
            homes(s, at, h, state, i);
        }
        large(s, state);
    });
    if state == 2 {
        // Kilns and jars: the town was full of potters.
        for i in 0..s.steps(14, 7, 0) {
            let p = Vec2::new(-17. + 34. * spread(i), 11. + 2. * spread(i + 9));
            s.roundel(BRICK, p.into(), &[(0.35, 0.6), (0.55, 1.1), (0.3, 1.6)]);
        }
        for x in [-30., 32.] {
            s.cupola(BRICK, Vec2::new(x, 36.), 0.6, 2.2, 2.4);
        }
    }
}

fn homes(s: &mut Site, at: [f32; 4], h: f32, state: usize, seed: usize) {
    let [x, z, l, w] = at;
    if state == 2 {
        // Six to ten rooms under flat roofs of poplar and mud, at two heights.
        let step = 0.36 + 0.28 * spread(seed);
        let cut = l * step;
        s.block(PLASTER, [x - 0.5 * (l - cut), z, cut, w], 0.3, h + 0.7);
        s.block(
            ROOF,
            [x - 0.5 * (l - cut), z, cut - 0.6, w - 0.6],
            h + 0.7,
            h + 0.8,
        );
        s.block(PLASTER, [x + 0.5 * cut, z, l - cut, w], 0.3, h);
        s.block(ROOF, [x + 0.5 * cut, z, l - cut - 0.6, w - 0.6], h, h + 0.1);
        for side in [-1., 1.] {
            let u = x + side * 0.22 * l;
            s.block(DARK, [u, z + side * 0.5 * w, 0.9, 0.12], 0.6, 2.2);
            let beam = z + side * (0.5 * w + 0.2);
            for k in 0..s.steps(5, 0, 0) {
                let u = x + l * (0.14 + 0.18 * k as f32 - 0.5);
                s.block(TIMBER, [u, beam, 0.18, 0.5], h - 0.5, h - 0.32);
            }
        }
        if seed.is_multiple_of(3) {
            s.climb(
                PLASTER,
                Vec3::new(x - 2., 0., z - 0.5 * w - 0.6),
                Vec3::new(x + 2.6, h, z - 0.5 * w - 0.6),
                1.1,
                0.,
            );
        }
        return;
    }
    let mean = if state == 1 { 1.8 } else { 0.9 };
    let c = if state == 1 { CHAR } else { MUD };
    for side in [-1., 1.] {
        s.broken(MUD, [x + side * 0.5 * (l - 0.7), z, 0.7, w], 0.3, mean);
        s.broken(c, [x, z + side * 0.5 * (w - 0.7), l - 1.4, 0.7], 0.3, mean);
    }
    s.broken(c, [x + 0.1 * l, z, 0.6, w - 1.4], 0.3, mean);
    s.broken(MUD, [x, z - 0.12 * w, l - 1.4, 0.6], 0.3, 0.8 * mean);
}

fn large(s: &mut Site, state: usize) {
    let [x, z, l, w] = BIG;
    // Inner walls as lines `[x0, z0, x1, z1]` from the middle.
    let lines = [
        [-16., 4., 16., 4.],
        [-16., -4., 16., -4.],
        [-6., -12., -6., 12.],
        [5., -12., 5., -4.],
        [5., 4., 5., 12.],
        [11., -4., 11., 4.],
    ];
    match state {
        2 => {
            let h = 4.6;
            s.room(
                PLASTER,
                BIG,
                1.2,
                [0.3, h],
                [[0., 0.], [2., 2.6], [0., 0.], [1.6, 2.6]],
            );
            s.block(ROOF, [x - 11., z, 10., w - 0.6], h - 0.3, h + 0.2);
            s.block(ROOF, [x + 5., z - 8., 21., 7.6], h - 0.3, h + 0.2);
            s.block(ROOF, [x + 5., z + 8., 21., 7.6], h - 0.3, h + 0.2);
            // A stair turned round a pier to the upper floor.
            s.block(PLASTER, [x - 11., z - 6., 9., 10.], h, h + 2.8);
            s.block(ROOF, [x - 11., z - 6., 9.4, 10.4], h + 2.8, h + 3.1);
            for k in 0..s.steps(6, 3, 0) {
                let u = x - 15. + 6. * k as f32;
                s.block(PLASTER, [u, z + 0.5 * w + 0.3, 1.1, 0.8], 0.3, h - 0.4);
            }
        }
        _ => {
            let mean = if state == 1 { 2.4 } else { 1.5 };
            let c = if state == 1 { CHAR } else { MUD };
            for side in [-1., 1.] {
                s.broken(c, [x + side * 0.5 * (l - 1.2), z, 1.2, w], 0.3, mean);
                s.broken(c, [x, z + side * 0.5 * (w - 1.2), l - 2.4, 1.2], 0.3, mean);
            }
            for [x0, z0, x1, z1] in lines {
                let at = [
                    x + 0.5 * (x0 + x1),
                    z + 0.5 * (z0 + z1),
                    (x1 - x0).max(0.9),
                    (z1 - z0).max(0.9),
                ];
                s.broken(c, at, 0.3, 0.85 * mean);
            }
            if state == 1 {
                // Charred beams across the rooms.
                for i in 0..s.steps(12, 6, 3) {
                    let p = Vec2::new(x - 13. + 26. * spread(i), z - 9. + 18. * spread(i + 31));
                    let way = Vec2::from_angle(3. * spread(i + 5)) * 2.4;
                    s.beam(DARK, point(p - way, 0.9), point(p + way, 1.9), 0.14);
                }
            }
        }
    }
}
