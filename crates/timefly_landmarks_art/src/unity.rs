//! The Statue of Unity.

use crate::geometry::{oval, taper};
use crate::models::{Lod, Model};
use crate::parts::{battered, face, wire};
use crate::prelude::*;

const BRONZE: [u8; 3] = [142, 115, 86];
const FOLD: [u8; 3] = [122, 99, 76];

/// Boxes follow individual members, leaving the space around them open.
fn member(m: &mut Model, colour: [u8; 3], a: Vec3, b: Vec3, r: f32) {
    taper(m.part(colour), a, b, r, r);
    let n = ((b - a).length() / 20.).ceil() as usize;
    for k in 0..n {
        let lo = a.lerp(b, k as f32 / n as f32);
        let hi = a.lerp(b, (k + 1) as f32 / n as f32);
        m.collide((lo + hi) / 2., (hi - lo).abs() + Vec3::splat(1.6 * r));
    }
}

/// Patel faces the Narmada dam in a dhoti, long tunic, shawl and sandals.
pub fn unity(lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let plinth = [160, 143, 124];
    battered(
        &mut m,
        plinth,
        Vec2::ZERO,
        (-2., Vec2::new(87., 94.)),
        (43., Vec2::new(70., 72.)),
    );
    battered(
        &mut m,
        [181, 163, 142],
        Vec2::ZERO,
        (43., Vec2::new(70., 72.)),
        (58., Vec2::new(63., 64.)),
    );
    let sides = if lod == Lod::Far { 12 } else { 22 };
    // Elliptical sections preserve the broad shoulder line and narrow profile.
    let layer = |m: &mut Model, col: [u8; 3], rings: &[[f32; 5]]| {
        for pair in rings.windows(2) {
            let point = |r: [f32; 5], j: usize| {
                let t = std::f32::consts::TAU * j as f32 / sides as f32;
                Vec3::new(r[0] + r[2] * t.cos(), r[4], r[1] + r[3] * t.sin())
            };
            let mesh = m.part(col);
            for j in 0..sides {
                let a = point(pair[0], j);
                let b = point(pair[0], j + 1);
                let c = point(pair[1], j + 1);
                let d = point(pair[1], j);
                face(
                    mesh,
                    &[a, b, c, d],
                    (a + b) * 0.5 - Vec3::new(pair[0][0], pair[0][4], pair[0][1]),
                );
            }
            let (lo, hi) = (pair[0], pair[1]);
            m.collide(
                Vec3::new(
                    (lo[0] + hi[0]) / 2.,
                    (lo[4] + hi[4]) / 2.,
                    (lo[1] + hi[1]) / 2.,
                ),
                Vec3::new(lo[2] + hi[2], hi[4] - lo[4], lo[3] + hi[3]),
            );
        }
    };
    for s in [-1., 1.] {
        let x = s * 3.;
        oval(
            m.part(FOLD),
            Vec3::new(4. + x, 61., s * 9.),
            Vec3::new(10., 3.1, 4.4),
        );
        layer(
            &mut m,
            BRONZE,
            &[
                [x, s * 9., 4.6, 4., 61.],
                [x, s * 9., 4.1, 3.8, 73.],
                [x, s * 8., 7.8, 7., 86.],
                [x * 0.5, s * 8., 8., 8.2, 115.],
                [0., s * 7., 10., 8., 135.],
            ],
        );
    }
    layer(
        &mut m,
        BRONZE,
        &[
            [0., 0., 13., 15., 102.],
            [0., 0., 13.2, 18.2, 122.],
            [0., 0., 10.9, 15.4, 145.],
            [-0.5, 0., 11.8, 19.2, 173.],
            [-1., 0., 11.4, 23., 186.],
            [-0.5, 0., 8., 14., 195.],
            [0., 0., 6.2, 7., 201.],
        ],
    );
    for s in [-1., 1.] {
        let shoulder = Vec3::new(-1., 184., s * 19.);
        let elbow = Vec3::new(-1., 155., s * 22.);
        let hand = Vec3::new(5., 133., s * 19.);
        member(&mut m, BRONZE, shoulder, elbow, 5.2);
        member(&mut m, BRONZE, elbow, hand, 4.);
        oval(m.part(BRONZE), hand - Vec3::Y * 4., Vec3::new(3.3, 6., 3.1));
    }
    layer(
        &mut m,
        BRONZE,
        &[
            [1., 0., 5.3, 6., 195.],
            [3., 0., 6.8, 6.7, 202.],
            [3., 0., 8.1, 8.3, 207.],
            [2., 0., 10.3, 9.3, 217.],
            [1., 0., 10.5, 9.1, 227.],
            [0., 0., 9.5, 8.5, 233.],
            [-0.6, 0., 7.2, 6.8, 237.],
            [-1., 0., 0.1, 0.1, 240.],
        ],
    );
    oval(
        m.part(BRONZE),
        Vec3::new(12., 216., 0.),
        Vec3::new(2.5, 3.6, 2.),
    );
    for s in [-1., 1.] {
        oval(
            m.part(BRONZE),
            Vec3::new(0.6, 217., s * 9.2),
            Vec3::new(2., 4., 1.6),
        );
    }
    // The shawl crosses the chest and hangs over the left shoulder.
    for k in 0..if lod == Lod::Far { 3 } else { 9 } {
        let d = k as f32 * 0.86;
        let a = Vec3::new(4., 193. - d * 0.3, -16. + d);
        let b = Vec3::new(11., 172. - d, -3.);
        let c = Vec3::new(8., 151. - d, 11.);
        wire(m.part(FOLD), a, b, 1.2);
        wire(m.part(FOLD), b, c, 1.2);
    }
    Some(m)
}
