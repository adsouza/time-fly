//! Tangya, where one family ruled the Tujia people of these hills for the emperor: the stone gate
//! he gave them, two stone horses, and streets with nobody on them. `+z` looks down the hill.
use super::*;

const SAND: Colour = [172, 158, 130];
const MOSSY: Colour = [128, 130, 104];
const TURFED: Colour = [102, 120, 66];
const LOOK: Look = Look {
    post: [112, 74, 52],
    wall: [142, 98, 66],
    tile: [84, 84, 80],
};

pub(super) fn archway(s: &mut Site) {
    s.block(TURFED, [0., 0., 72., 64.], 0., LOW);
    // The way up, and the terraces of the seat behind the gate.
    s.block(SAND, [0., 16., 6., 30.], 0., LOW + 0.14);
    s.block(TURFED, [0., -19., 60., 24.], 0., LOW + 1.2);
    s.walling(
        MOSSY,
        [Vec2::new(-30., -7.), Vec2::new(-4., -7.)],
        0.9,
        [0., LOW + 1.5],
    );
    s.walling(
        MOSSY,
        [Vec2::new(4., -7.), Vec2::new(30., -7.)],
        0.9,
        [0., LOW + 1.5],
    );
    s.climb(
        SAND,
        Vec3::new(0., LOW, -3.4),
        Vec3::new(0., LOW + 1.2, -7.),
        7.,
        0.,
    );
    gate(s);
    for side in [-1., 1.] {
        horse(s, Vec2::new(side * 8., 14.), side);
    }
    if s.phase == Some("town") {
        s.hall(LOOK, [0., -20., 20., 10.], LOW + 1.2, 5, [4.2, 4.]);
        for (x, z) in [
            (-22., -20.),
            (22., -20.),
            (-24., 6.),
            (24., 6.),
            (-24., 22.),
            (24., 22.),
        ] {
            let lo = if z < 0. { LOW + 1.2 } else { LOW };
            s.block(STONE, [x, z, 11., 8.6], 0., lo + 0.4);
            s.block(LOOK.wall, [x, z, 10., 7.4], lo + 0.4, lo + 3.6);
            s.gable(LOOK.tile, [x, z, 12., 10.], lo + 3.6, 2.4);
            s.block(SHADE, [x, z + 3.74, 1.5, 0.1], lo + 0.4, lo + 2.6);
        }
    } else {
        // Foundations, house by house along paved lanes.
        for (i, (x, z)) in [
            (-22., -20.),
            (22., -20.),
            (0., -21.),
            (-24., 6.),
            (24., 6.),
            (-24., 22.),
            (24., 22.),
        ]
        .into_iter()
        .enumerate()
        {
            let lo = if z < 0. { LOW + 1.1 } else { LOW - 0.1 };
            for (a, b, l, w) in [
                (0., -4., 11., 0.8),
                (0., 4., 11., 0.8),
                (-5., 0., 0.8, 8.),
                (5., 0., 0.8, 8.),
            ] {
                let h = 1. + 0.8 * spread(i * 7 + (a + b + 9.) as usize);
                s.block(MOSSY, [x + a, z + b, l, w], lo, lo + h);
            }
        }
    }
    s.trees(Vec2::new(34., 30.), 60, LOW, |p| {
        p.x.abs() > 31. || p.y < -31.5 || (p.y > 27. && p.x.abs() > 8.)
    });
}

/// Four pillars, three ways through, and two roofs of stone over carved beams.
fn gate(s: &mut Site) {
    let w = 0.62;
    s.block(SAND, [0., 0., 10., 4.4], 0., LOW + 0.3);
    let lo = LOW + 0.3;
    for (x, h) in [(-4., 4.6), (-1.75, 6.1), (1.75, 6.1), (4., 4.6)] {
        s.block(SAND, [x, 0., w, w], lo - 0.2, lo + h);
        // A drum stone holds each pillar up, front and back.
        for v in [-1., 1.] {
            s.taper(
                MOSSY,
                [x, v * 0.95, 0.44, 1.3],
                lo - 0.1,
                lo + 1.7,
                [0.4, 0.3],
            );
        }
    }
    for side in [-1., 1.] {
        let x = side * 2.87;
        s.block(SAND, [x, 0., 2.3, 0.5], lo + 3., lo + 3.5);
        s.block(MOSSY, [x, 0., 2., 0.36], lo + 3.5, lo + 4.);
        s.block(SAND, [x, 0., 2.3, 0.5], lo + 4., lo + 4.3);
        let p = Vec2::new(side * 3.2, 0.);
        s.block(SAND, [p.x, 0., 3.2, 1.7], lo + 4.25, lo + 4.55);
        s.swept_roof(SAND, p, Vec2::new(1.75, 1.), 1.2, [lo + 4.4, 0.6]);
        s.block(SAND, [p.x, 0., 2.6, 0.24], lo + 4.9, lo + 5.2);
    }
    // The name on both sides is the emperor's: "Seat of the pacifier of Jingnan" to the front.
    s.block(SAND, [0., 0., 3.6, 0.5], lo + 3.2, lo + 3.8);
    s.block(MOSSY, [0., 0., 3., 0.36], lo + 3.8, lo + 4.9);
    s.block(SAND, [0., 0., 3.6, 0.5], lo + 4.9, lo + 5.3);
    s.block(MOSSY, [0., 0., 3., 0.36], lo + 5.3, lo + 5.8);
    s.block(SAND, [0., 0., 5., 2.2], lo + 5.8, lo + 6.25);
    s.swept_roof(SAND, Vec2::ZERO, Vec2::new(2.7, 1.25), 1.9, [lo + 6.1, 0.7]);
    s.block(SAND, [0., 0., 4., 0.28], lo + 6.7, LOW + 7.15);
}

/// A saddled stone horse with a groom at its head, of 1611.
fn horse(s: &mut Site, p: Vec2, side: f32) {
    s.placed(p, 0.5 * PI, |s| {
        s.block(MOSSY, [0., 0., 3.4, 1.6], 0., LOW + 0.4);
        let y = LOW + 0.4;
        for (x, z) in [(-0.8, -0.3), (-0.8, 0.3), (0.8, -0.3), (0.8, 0.3)] {
            s.block(SAND, [x, z, 0.32, 0.3], y - 0.1, y + 1.);
        }
        s.block(SAND, [0., 0., 2.2, 0.86], y + 0.9, y + 1.7);
        s.block(MOSSY, [-0.1, 0., 0.8, 0.98], y + 1.2, y + 1.85);
        s.beam(
            SAND,
            Vec3::new(0.9, y + 1.5, 0.),
            Vec3::new(1.5, y + 2.3, 0.),
            0.28,
        );
        s.beam(
            SAND,
            Vec3::new(1.4, y + 2.3, 0.),
            Vec3::new(2., y + 2., 0.),
            0.2,
        );
        let man = Vec2::new(1.7, side * 0.9);
        let line = [
            (0.32, 0.),
            (0.28, y + 1.3),
            (0.14, y + 1.4),
            (0.2, y + 1.6),
            (0., y + 1.85),
        ];
        s.post(SAND, man, &line, s.steps(8, 6, 5));
    });
}
