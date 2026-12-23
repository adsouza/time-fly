//! The tomb of Khoja Ahmed Yasawi in Turkistan, that Timur began in 1389 and never finished: when
//! he died in 1405 the builders went home, and the great porch still has their poles in it. Its
//! blue-green dome is the widest of brick in Central Asia. A fly can go in under it.
//!
//! `+z` looks south-east, out of the porch.
use super::super::super::super::super::parts::hollow_dome;
use super::*;

/// Half the width, and where the back and the porch's face stand.
const SIDE: f32 = 23.2;
const BACK: f32 = -31.4;
const FRONT: f32 = 31.4;
const HALL: f32 = 18.2;
const ROOF: f32 = 18.;

pub(super) fn tomb(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let fort = stage == "fort";
    s.block(
        if fort { LOESS } else { FLAGS },
        [0., 0., 92., 96.],
        0.,
        LOW,
    );
    s.with_finish(Finish::Brick, |s| {
        body(s, fort);
        porch(s);
        domes(s, fort);
    });
    if fort {
        ramparts(s);
    } else if stage == "now" {
        for i in 0..8 {
            let p = Vec2::new(
                if i % 2 == 0 { -38. } else { 38. },
                34. - 18. * (i / 2) as f32,
            );
            s.tree(p, LOW, 6. + 2. * spread(i));
        }
    }
}

fn body(s: &mut Site, fort: bool) {
    let mid = 0.5 * (BACK + 21.);
    let at = [0., mid, 2. * SIDE, 21. - BACK];
    let hall = [0., 0., HALL, HALL];
    let way = [0., 15.6, 5., 13.];
    s.slab_round(BUFF, at, &[hall, way], 0., ROOF);
    s.block(BUFF, way, 8.6, ROOF);
    s.block(FLAGS, [0., 6., HALL, 32.], 0., LOW + 0.2);
    // The copper cauldron for a whole town, in the middle of the hall.
    let pot = [
        (0.5, LOW + 0.2),
        (0.6, 1.5),
        (1.25, 2.4),
        (1.3, 3.1),
        (0., 3.12),
    ];
    s.post([92, 104, 88], Vec2::ZERO, &pot, s.steps(16, 10, 6));
    if !s.near() {
        return;
    }
    // Tiles on the sides and the back, in panels between bands of writing.
    let tiles = [TURQUOISE, COBALT];
    let worn = |i: usize| fort && spread(i * 7) < 0.45;
    let mut k = 0;
    for side in [-1., 1.] {
        for i in 0..8 {
            for (j, y) in [2.4, 9.4].into_iter().enumerate() {
                k += 1;
                if worn(k) {
                    continue;
                }
                let z = BACK + 3.4 + 6.4 * i as f32;
                let x = side * SIDE;
                let pair = [tiles[(i + j) % 2], tiles[(i + j + 1) % 2]];
                let at = Vec3::new(x, y + 3., z);
                lozenge(s, pair, at, Vec2::X * side, Vec2::new(6., 6.4));
            }
        }
        s.block(COBALT, [side * SIDE, mid, 0.3, 21. - BACK - 1.], 16., 17.2);
    }
    for i in 0..6 {
        let x = 7.4 * (i as f32 - 2.5);
        for (j, y) in [2.4, 9.4].into_iter().enumerate() {
            let pair = [tiles[(i + j) % 2], CREAM];
            let at = Vec3::new(x, y + 3., BACK);
            lozenge(s, pair, at, Vec2::NEG_Y, Vec2::new(7., 6.4));
        }
    }
    s.block(COBALT, [0., BACK, 2. * SIDE - 1., 0.3], 16., 17.2);
}

/// The porch, bare brick: the arch, a wall on each side and a round tower at each corner.
fn porch(s: &mut Site) {
    let deep = FRONT - 21.;
    let z = 21. + 0.5 * deep;
    if s.near() {
        s.bay(
            FIRED,
            Vec2::new(0., z),
            0.,
            [18.4, 30., 37.4],
            [13.6, deep],
            true,
        );
    } else {
        s.block(FIRED, [0., z, 32., deep], 0., 37.4);
        s.panel(NIGHT, Vec2::new(0., FRONT), Vec2::Y, [18.4, 30.], 0.);
    }
    // The wall at its back, over the door.
    s.slab_round(BUFF, [0., 21.8, 18.6, 1.6], &[[0., 21.8, 5., 3.]], 0., 31.);
    s.block(BUFF, [0., 21.8, 5., 1.6], 8.6, 31.);
    for side in [-1., 1.] {
        s.block(FIRED, [side * 19.4, z, 7.6, deep], 0., 27.);
        let p = Vec2::new(side * 21.6, FRONT - 1.6);
        let tower = [(4.6, 0.), (4.2, 2.), (3.7, 24.), (4., 25.4), (3.4, 27.8)];
        s.post(FIRED, p, &tower, s.steps(18, 12, 8));
        if s.near() {
            // The builders' poles, still sticking out of the wall.
            for i in 0..s.steps(12, 6, 0) {
                let y = 9. + 2.5 * i as f32;
                let x = side * (10.8 + 3. * spread(i * 5));
                let a = Vec3::new(x, y, FRONT - 0.4);
                s.rod(TIMBER, a, a + Vec3::Z * 1.5, 0.12);
                let b = Vec3::new(side * 9.4, y, z + 4. * (spread(i * 3) - 0.5));
                s.rod(TIMBER, b, b - Vec3::X * side * 1.6, 0.12);
            }
        }
    }
}

fn domes(s: &mut Site, fort: bool) {
    let skin = if fort {
        [112, 142, 134]
    } else {
        [62, 150, 156]
    };
    let r = 0.5 * HALL;
    s.slab_round(
        BUFF,
        [0., 0., HALL + 5., HALL + 5.],
        &[[0., 0., HALL, HALL]],
        ROOF,
        25.,
    );
    // Across the corners, where the square turns round.
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let far = r + 0.4;
        let line =
            [[far, far], [far, r - 5.6], [r - 5.6, far]].map(|p| Vec2::from(p) * Vec2::new(x, z));
        s.polygon(BUFF, &line, 23.6, 25.);
    }
    s.ring(BUFF, Vec2::ZERO, [r - 0.6, r + 1.7], 25., 27.6);
    if s.near() {
        let (n, rings) = (s.steps(36, 20, 8), s.steps(9, 5, 3));
        hollow_dome(
            &mut s.m,
            Vec2::ZERO,
            0.,
            TAU,
            r - 0.5,
            r + 1.2,
            27.6,
            11.1,
            n,
            rings,
            skin,
            CREAM,
            BUFF,
            12,
        );
    } else {
        s.onion(skin, Vec2::ZERO, 27.6, [r + 1.2, 11.1], 0.);
    }
    // The ribbed dome over the grave, on a tall drum with a band of writing.
    let p = Vec2::new(0., BACK + 8.6);
    let n = s.steps(28, 16, 8);
    s.block(BUFF, [p.x, p.y, 13., 13.], ROOF, 19.4);
    s.post(COBALT, p, &[(5.1, 19.4), (5.1, 23.6)], n);
    s.post(CREAM, p, &[(5.2, 21.), (5.2, 22.6)], n);
    s.onion(skin, p, 23.6, [5.4, 6.6], 0.14);
    for i in 0..s.steps(20, 10, 0) {
        let out = radial(i, s.steps(20, 10, 1));
        let rib = [(5.35, 23.7), (5.95, 25.4), (5.3, 27.4), (3.4, 29.2)];
        for w in rib.windows(2) {
            s.rod(
                skin,
                point(p + out * w[0].0, w[0].1),
                point(p + out * w[1].0, w[1].1),
                0.24,
            );
        }
    }
}

/// The mud walls of the khan's fort, which used the tomb as its keep.
fn ramparts(s: &mut Site) {
    for side in [-1., 1.] {
        s.taper(ADOBE, [side * 41., 0., 6., 90.], 0., 7., [2.6, 88.]);
        s.taper(ADOBE, [0., -43., 88., 6.], 0., 7., [86., 2.6]);
        s.taper(ADOBE, [side * 24.6, 43., 39., 6.], 0., 7., [38., 2.6]);
        s.post(
            ADOBE,
            Vec2::new(side * 40., 42.),
            &[(5.4, 0.), (4.2, 8.4)],
            s.steps(12, 8, 6),
        );
        s.post(
            ADOBE,
            Vec2::new(side * 40., -42.),
            &[(5.4, 0.), (4.2, 8.4)],
            s.steps(12, 8, 6),
        );
    }
}
