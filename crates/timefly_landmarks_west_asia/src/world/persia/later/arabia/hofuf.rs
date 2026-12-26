//! Qasr Ibrahim in Hofuf, the fort that ruled the palm groves of Al-Ahsa: walls and towers of mud
//! brick round a white mosque with a wide dome, built for the Ottomans in the 1550s, and the
//! barracks and the baths of the governors after them.
//!
//! `+x` is east, `+z` south. The gate is in the west.
use super::*;

const HALF: Vec2 = Vec2::new(57., 61.);
const FORT: Colour = [198, 170, 130];
const LIME: Colour = [230, 220, 200];
const TOP: f32 = 7.2;

pub(super) fn fort(s: &mut Site) {
    s.block(DUST, [0., 0., 126., 134.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        walls(s);
        mosque(s);
        barracks(s);
    });
    // Palms by the wall.
    for i in 0..s.steps(9, 5, 0) {
        palm(
            s,
            Vec2::new(20. + 8. * spread(i), -30. + 8. * i as f32),
            0.3,
            6. + 2. * spread(i),
        );
    }
}

fn walls(s: &mut Site) {
    let whole = [0., 0., 2. * HALF.x, 2. * HALF.y];
    let gate = [[4.2, 4.6], [0., 0.], [0., 0.], [0., 0.]];
    s.room(FORT, whole, 1.8, [0., TOP], gate);
    s.teeth(FORT, whole, TOP, 1.8);
    let (x, z) = (HALF.x, HALF.y);
    for (i, p) in [
        [-x, -z],
        [x, -z],
        [x, z],
        [-x, z],
        [x, 4.],
        [0., z],
        [0., -z],
    ]
    .into_iter()
    .map(Vec2::from)
    .enumerate()
    {
        if i < 4 {
            let n = s.steps(16, 10, 6);
            s.post(FORT, p, &[(4.6, 0.), (3.9, 9.6), (4.2, 9.8), (4.1, 11.)], n);
            for k in 0..s.steps(12, 0, 0) {
                let q = p + Vec2::from_angle(TAU * k as f32 / 12.) * 3.7;
                s.post(FORT, q, &[(0.5, 11.), (0., 12.1)], 4);
            }
        } else {
            s.taper(FORT, [p.x, p.y, 7.4, 7.4], 0., 9.4, [6.4, 6.4]);
            s.teeth(FORT, [p.x, p.y, 6.4, 6.4], 9.4, 1.3);
        }
    }
    // The gatehouse, two towers and a tall arch.
    for side in [-1., 1.] {
        s.taper(FORT, [-x, side * 5.4, 5., 5.], 0., 10.4, [4.2, 4.2]);
        s.teeth(FORT, [-x, side * 5.4, 4.2, 4.2], 10.4, 1.);
    }
    let lintel = [-x, 0., 2.6, 6.2];
    s.block(FORT, lintel, TOP, 9.);
    s.panel(LIME, Vec2::new(-x - 1.3, 0.), Vec2::NEG_X, [3.6, 1.2], 7.4);
}

/// One great dome over the hall of prayer, a porch of small ones, and a round minaret.
fn mosque(s: &mut Site) {
    let [x, z] = [-30., 30.];
    s.block(LIME, [x, z, 19., 19.], 0., 7.6);
    s.teeth(LIME, [x, z, 19., 19.], 7.6, 1.6);
    let n = s.steps(24, 14, 8);
    s.post(LIME, Vec2::new(x, z), &[(8.4, 7.6), (8.4, 9.)], n);
    s.onion(LIME, Vec2::new(x, z), 9., [8.2, 7.4], 0.02);
    // The porch on the east.
    let porch = [x + 12.4, z, 5.8, 19.];
    s.block(LIME, porch, 5.2, 6.);
    s.block(FLAGS, porch, 0., 1.);
    for i in 0..5 {
        s.placed(
            Vec2::new(x + 15., z + 3.8 * (i as f32 - 2.)),
            0.5 * PI,
            |s| {
                s.bay(LIME, Vec2::ZERO, 0., [2.8, 4.4, 5.2], [1., 0.7], true);
            },
        );
        let p = Vec2::new(x + 12.4, z + 3.8 * (i as f32 - 2.));
        s.onion(LIME, p, 6., [1.7, 1.3], 0.);
    }
    s.panel(TIMBER, Vec2::new(x + 9.5, z), Vec2::X, [2., 3.4], 1.);
    if s.near() {
        for i in 0..4 {
            let u = 4.4 * (i as f32 - 1.5);
            s.panel(NIGHT, Vec2::new(x + u, z + 9.5), Vec2::Y, [1.2, 2.6], 2.2);
            s.panel(
                NIGHT,
                Vec2::new(x - 9.5, z + u),
                Vec2::NEG_X,
                [1.2, 2.6],
                2.2,
            );
        }
    }
    let p = Vec2::new(x + 12., z - 12.6);
    let n = s.steps(14, 9, 6);
    s.post(
        LIME,
        p,
        &[(1.9, 0.), (1.5, 14.), (2.3, 14.8), (2.3, 15.6)],
        n,
    );
    s.post(LIME, p, &[(1.1, 15.6), (1., 18.4)], n);
    s.onion(LIME, p, 18.4, [1.1, 1.8], 0.1);
}

/// Long rooms for the soldiers along the north and east walls, stables, a bath and the
/// commander's house on its platform.
fn barracks(s: &mut Site) {
    let (x, z) = (HALF.x, HALF.y);
    for (at, out, n) in [
        ([4., -z + 6., 84., 8.], Vec2::Y, 16),
        ([x - 6., -8., 8., 76.], Vec2::NEG_X, 14),
        ([24., z - 6., 52., 8.], Vec2::NEG_Y, 10),
    ] {
        s.block(FORT, at, 0., 4.8);
        let rim = [at[0], at[1], at[2] + 0.1, at[3] + 0.1];
        s.room(FORT, rim, 0.35, [4.8, 5.5], [[0., 0.]; 4]);
        let mid = Vec2::new(at[0], at[1]) + out * 0.5 * at[2].min(at[3]);
        let along = out.perp() * 0.5 * at[2].max(at[3]);
        s.blind(NIGHT, [mid - along, mid + along], out, n, [LOW, 1.8, 3.1]);
    }
    s.block(FORT, [2., -20., 20., 14.], 0., 4.2);
    s.block(LIME, [2., -20., 13., 10.], 4.2, 8.6);
    s.teeth(LIME, [2., -20., 13., 10.], 8.6, 1.4);
    s.blind(
        NIGHT,
        [Vec2::new(-4., -15.), Vec2::new(8., -15.)],
        Vec2::Y,
        4,
        [4.6, 1.4, 2.6],
    );
    // The bath, a cluster of low domes.
    s.block(LIME, [6., 28., 13., 11.], 0., 3.6);
    for (dx, dz, r) in [(-2.4, 0., 3.), (3.6, -2.4, 1.7), (3.6, 2.4, 1.7)] {
        s.onion(LIME, Vec2::new(6. + dx, 28. + dz), 3.6, [r, 0.8 * r], 0.);
    }
}
