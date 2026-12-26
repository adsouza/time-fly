//! The Nasseef House in Jeddah: a merchant's palace of coral stone from the 1870s, its front hung
//! with tall bays of carved wood that let the sea wind in, and before it the neem that was for a
//! long time the only tree in the town.
//!
//! `+z` looks north-west over the square.
use super::*;

const HALF: Vec2 = Vec2::new(14.4, 12.);
const CORAL: Colour = [226, 214, 190];
const TEAK: Colour = [122, 82, 52];
const LATTICE: Colour = [88, 58, 38];
const FLOOR: f32 = 4.4;

pub(super) fn house(s: &mut Site) {
    s.block(FLAGS, [0., 4., 44., 48.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        s.block(CORAL, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., 4. * FLOOR);
        // Two floors more over the middle, and a room on the roof for the summer nights.
        s.block(CORAL, [0., -3., 21., 16.], 4. * FLOOR, 5. * FLOOR);
        s.block(CORAL, [-3., -5., 11., 10.], 5. * FLOOR, 6. * FLOOR);
        let rim = [0., 0., 2. * HALF.x + 0.2, 2. * HALF.y + 0.2];
        s.room(
            CORAL,
            rim,
            0.4,
            [4. * FLOOR, 4. * FLOOR + 1.3],
            [[0., 0.]; 4],
        );
        s.room(
            CORAL,
            [0., -3., 21.2, 16.2],
            0.3,
            [5. * FLOOR, 5. * FLOOR + 1.1],
            [[0., 0.]; 4],
        );
        for f in 1..5 {
            let y = FLOOR * f as f32;
            s.block(
                CORAL,
                [0., 0., 2. * HALF.x + 0.36, 2. * HALF.y + 0.36],
                y - 0.2,
                y + 0.12,
            );
        }
    });
    front(s);
    // The other sides have smaller bays.
    for f in 0..4 {
        for i in 0..3 {
            let z = -7.4 + 7.4 * i as f32;
            for side in [-1., 1.] {
                let at = Vec2::new(side * HALF.x, z);
                bay(
                    s,
                    at,
                    Vec2::X * side,
                    [2.2, 2.7, 0.7],
                    FLOOR * f as f32 + 1.1,
                );
            }
            let at = Vec2::new(-9. + 9. * i as f32, -HALF.y);
            bay(s, at, Vec2::NEG_Y, [2.2, 2.7, 0.7], FLOOR * f as f32 + 1.1);
        }
    }
    s.block(
        LATTICE,
        [-3., 0.05, 9., 0.3],
        5. * FLOOR + 1.,
        6. * FLOOR - 0.8,
    );
    s.block(TEAK, [-3., -5., 12.4, 11.4], 6. * FLOOR, 6. * FLOOR + 0.35);
    neem(s);
}

/// The door under a bay three floors high, and one more on either hand.
fn front(s: &mut Site) {
    let z = HALF.y;
    let out = Vec2::Y;
    bay(s, Vec2::new(0., z), out, [5.6, 11.6, 1.9], FLOOR + 0.7);
    for side in [-1., 1.] {
        for f in 1..4 {
            let at = Vec2::new(side * 7.2, z);
            bay(s, at, out, [2.7, 3.2, 1.1], FLOOR * f as f32 + 0.6);
        }
        for x in [4.6, 7.6, 11.4] {
            s.panel(LATTICE, Vec2::new(side * x, z), out, [1.4, 2.3], 1.4);
        }
        s.block(LATTICE, [side * 12., z, 2.4, 0.3], FLOOR + 1., FLOOR + 3.4);
        s.block(
            LATTICE,
            [side * 12., z, 2.4, 0.3],
            3. * FLOOR + 1.,
            3. * FLOOR + 3.4,
        );
    }
    s.panel(CORAL, Vec2::new(0., z + 0.05), out, [4.4, 4.5], 0.);
    s.panel(TEAK, Vec2::new(0., z + 0.1), out, [2.7, 3.7], LOW);
    s.climb(
        FLAGS,
        Vec3::new(0., LOW, z + 3.4),
        Vec3::new(0., 1.3, z + 0.2),
        6.,
        0.,
    );
}

/// A rawashin, `[wide, high, deep]`: a box of lattice on brackets under a small sloped hood.
fn bay(s: &mut Site, at: Vec2, out: Vec2, [wide, high, deep]: [f32; 3], lo: f32) {
    s.placed(at, facing(out), |s| {
        let mid = 0.5 * deep;
        s.block(TEAK, [0., mid, wide, deep], lo, lo + high);
        s.taper(
            TEAK,
            [0., mid + 0.2, wide + 0.7, deep + 0.6],
            lo + high,
            lo + high + 0.6,
            [wide * 0.8, 0.3],
        );
        if !s.near() {
            return;
        }
        s.taper(
            TEAK,
            [0., 0.3 * deep, 0.6 * wide, 0.5 * deep],
            lo - 0.6,
            lo,
            [wide, deep],
        );
        let rows = (high / 1.3).round().max(2.) as usize;
        let columns = (wide / 0.9).round().max(2.) as usize;
        if !s.full() {
            s.block(
                LATTICE,
                [0., deep, 0.84 * wide, 0.12],
                lo + 0.4,
                lo + high - 0.3,
            );
            return;
        }
        for r in 0..rows {
            let y = lo + high * (r as f32 + 0.16) / rows as f32;
            let tall = 0.7 * high / rows as f32;
            for c in 0..columns {
                let x = wide * ((c as f32 + 0.5) / columns as f32 - 0.5);
                let p = Vec3::new(x, y, deep);
                pane(s, LATTICE, p, Vec2::Y, [0.72 * wide / columns as f32, tall]);
            }
            for side in [-1., 1.] {
                let p = Vec3::new(side * 0.5 * wide, y, mid);
                pane(s, LATTICE, p, Vec2::X * side, [0.7 * deep, tall]);
            }
        }
    });
}

/// The neem, broad and dark.
fn neem(s: &mut Site) {
    let p = Vec2::new(10., 20.5);
    s.post(TIMBER, p, &[(0.55, 0.3), (0.36, 4.6)], s.steps(8, 6, 4));
    for (i, [x, z, y, r]) in [
        [0., 0., 6.4, 3.4],
        [2.2, 1.2, 5.6, 2.4],
        [-2.3, 0.6, 5.4, 2.5],
        [0.4, -2.2, 5.8, 2.4],
    ]
    .into_iter()
    .enumerate()
    {
        let q = p + Vec2::new(x, z);
        s.beam(TIMBER, point(p, 3.4), point(q, y), 0.16);
        let line = [
            (0.4 * r, y - 0.55 * r),
            (r, y - 0.05 * r),
            (0.74 * r, y + 0.5 * r),
            (0., y + 0.8 * r + 0.1 * i as f32),
        ];
        s.post([72, 98, 52], q, &line, s.steps(9, 7, 5));
    }
}
