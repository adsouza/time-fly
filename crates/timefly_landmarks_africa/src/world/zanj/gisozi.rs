//! The Kigali Genocide Memorial on the hill of Gisozi. More than 250,000 people are buried under its
//! long plain slabs. There is a house to learn in, a wall for names, gardens, and a place to gather.
//!
//! `+x` is east, `+z` south. Shown only as it is today.
use super::*;

const BRICK: Colour = [168, 98, 72];
const TILE: Colour = [142, 78, 58];
const PALE: Colour = [206, 200, 188];
const CONCRETE: Colour = [168, 166, 160];
const ROSE: Colour = [190, 74, 84];

/// The way the terraces run, along the hill: the slabs' long sides lie on it.
const TURN: f32 = -0.64;
/// The graves: `[x, z]` of their middles.
const GRAVES: [[f32; 2]; 7] = [
    [-48., 51.],
    [38., 11.],
    [25., 23.],
    [11., 34.],
    [-2., 18.],
    [14., 4.],
    [-18., 31.],
];

pub(super) fn memorial(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (i, [x, z]) in GRAVES.into_iter().enumerate() {
            s.placed(Vec2::new(x, z), TURN, |s| {
                s.block(PALE, [0., 0., 15., 6.6], 0., 0.7);
                s.block(CONCRETE, [0., 0., 13.6, 5.2], 0.7, 1.);
                if i % 4 == 0 || i == 5 {
                    cover(s);
                }
            });
        }
        // The wall of names, dark and smooth.
        s.placed(Vec2::new(27., 44.), TURN, |s| {
            s.block(BASALT, [0., 0., 30., 0.6], 0., 2.7);
            s.block(PALE, [0., 1.6, 30., 2.4], 0., LOW);
        });
        s.placed(Vec2::new(-4., 46.), TURN, |s| flame(s));
    });
    s.with_finish(Finish::Plaster, |s| {
        house(s);
        for (x, z, l, w, turn) in [(-7., -28., 14., 12., 0.75), (-60., 33., 15., 7., TURN)] {
            s.placed(Vec2::new(x, z), turn, |s| {
                s.block(BRICK, [0., 0., l, w], 0., 3.1);
                s.taper(TILE, [0., 0., l + 1., w + 1.], 3.1, 4.7, [l - w * 0.6, 0.3]);
            });
        }
    });
    bowl(s);
    garden(s);
}

/// A roof on posts over a grave.
fn cover(s: &mut Site) {
    for x in [-8., 0., 8.] {
        for z in [-3.7, 3.7] {
            s.rod(CONCRETE, Vec3::new(x, 0., z), Vec3::new(x, 3.6, z), 0.12);
        }
    }
    s.taper(TILE, [0., 0., 18., 9.], 3.6, 4.8, [14., 0.4]);
}

/// The house of four round rooms, leaf by leaf, under one tiled roof.
fn house(s: &mut Site) {
    let mid = Vec2::new(-48., 7.);
    let n = s.steps(20, 12, 8);
    for i in 0..4 {
        let p = mid + Vec2::from_angle(0.785 + 1.571 * i as f32 + 0.1) * 9.;
        s.post(BRICK, p, &[(6.4, 0.), (6.4, 4.4)], n);
        s.post(TILE, p, &[(7.1, 4.3), (0., 7.2)], n);
        if s.near() {
            for k in 0..5 {
                let way = Vec2::from_angle(0.785 + 1.571 * i as f32 + 0.1 + 0.5 * (k as f32 - 2.));
                pane(s, DUSK, point(p + way * 6.36, 1.3), way, [1.1, 1.9]);
            }
        }
    }
    s.block(BRICK, [mid.x, mid.y, 13., 13.], 0., 5.);
    s.taper(TILE, [mid.x, mid.y, 14., 14.], 5., 8.8, [0.4, 0.4]);
}

/// The flame that burns for a hundred days from each 7 April, in its ring of water.
fn flame(s: &mut Site) {
    let n = s.steps(20, 12, 8);
    s.post(PALE, Vec2::ZERO, &[(4., 0.), (4., 0.62)], n);
    s.post([96, 128, 132], Vec2::ZERO, &[(3.4, 0.62), (3.4, 0.68)], n);
    s.post(
        CONCRETE,
        Vec2::ZERO,
        &[(0.9, 0.6), (0.6, 1.3), (1., 1.5)],
        n,
    );
    s.post(
        [232, 142, 58],
        Vec2::ZERO,
        &[(0.35, 1.5), (0.4, 1.8), (0., 2.5)],
        6,
    );
}

/// Steps of grass and stone in a half ring, looking at a stage under a light roof.
fn bowl(s: &mut Site) {
    let mid = Vec2::new(66., -30.);
    let n = s.steps(22, 14, 8);
    for k in 0..6 {
        let (r, h) = (10. + 2.3 * k as f32, 0.62 + 0.55 * k as f32);
        for i in 0..n {
            let on = |i: usize| mid + Vec2::from_angle(-0.95 + PI * i as f32 / n as f32) * r;
            let c = if k % 2 == 0 { PALE } else { LAWN };
            segment(&mut s.m, c, on(i), on(i + 1), 0., h, 2.3);
        }
    }
    s.placed(Vec2::new(60., -36.), 2.2, |s| {
        s.block(CONCRETE, [0., 0., 14., 7.], 0., 0.9);
        for x in [-7., 7.] {
            for z in [-3.4, 3.4] {
                s.rod(CONCRETE, Vec3::new(x, 0., z), Vec3::new(x, 5.6, z), 0.16);
            }
        }
        s.block(PALE, [0., 0., 16., 9.], 5.6, 5.9);
    });
}

/// Beds of roses, hedges, and young trees along the terraces.
fn garden(s: &mut Site) {
    for i in 0..12 {
        let along = Vec2::from_angle(TURN);
        let p = Vec2::new(4., 14.)
            + along * (8.5 * (i as f32 - 5.5))
            + along.perp() * if i % 2 == 0 { 29. } else { -13. };
        if p.distance(Vec2::new(-48., 7.)) < 22.
            || p.distance(Vec2::new(66., -30.)) < 27.
            || p.distance(Vec2::new(-7., -28.)) < 12.
        {
            continue;
        }
        s.tree(p, 0., 5. + 4. * spread(i));
    }
    for i in 0..5 {
        let p = Vec2::new(-20. + 6. * i as f32, 1. - 4.4 * i as f32);
        s.placed(p, TURN, |s| {
            s.block([92, 122, 70], [0., 0., 5., 2.4], 0., 0.7);
            for k in 0..s.steps(8, 4, 0) {
                s.block(
                    ROSE,
                    [0.6 * k as f32 - 2.1, 1.4 * (spread(k + i) - 0.5), 0.3, 0.3],
                    0.7,
                    0.95,
                );
            }
        });
    }
}
