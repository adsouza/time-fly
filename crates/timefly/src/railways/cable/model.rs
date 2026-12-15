//! Original cable railway vehicles. +X follows the car, the rail head is y=0.
use super::Kind;
use bevy::prelude::*;
use timefly_landmarks::geometry::{Builder, coloured_mesh, taper};

fn block(b: &mut Builder, center: [f32; 3], size: [f32; 3]) {
    b.cuboid(center.into(), size.into(), Quat::IDENTITY);
}

pub(super) fn car(kind: Kind) -> Mesh {
    let mut paint = Builder::default();
    let mut cream = Builder::default();
    let mut glass = Builder::default();
    let mut iron = Builder::default();
    let mut wood = Builder::default();
    let mut lamps = Builder::default();
    let street = kind != Kind::Funicular;
    let gauge = if street { 0.533 } else { 0.72 };
    block(&mut iron, [0., 0.48, 0.], [7.82, 0.23, 1.93]);
    block(&mut wood, [0., 0.65, 0.], [7.72, 0.14, 2.24]);
    for sign in [-1., 1.] {
        for x in [-2.86, -2.04, 2.04, 2.86] {
            let hub = Vec3::new(x, 0.33, sign * gauge);
            taper(
                &mut iron,
                hub - Vec3::Z * 0.1,
                hub + Vec3::Z * 0.1,
                0.29,
                0.29,
            );
        }
        block(&mut iron, [sign * 3.85, 0.54, 0.], [0.24, 0.32, 2.19]);
        block(&mut lamps, [sign * 3.85, 1.36, 0.], [0.15, 0.23, 0.25]);
    }
    if street {
        // Double-ended California cars have two open platforms. Powell
        // cars have a single open gripman's end and a longer rear saloon.
        let (mid, len) = if kind == Kind::California {
            (0., 3.36)
        } else {
            (-1.37, 4.26)
        };
        block(&mut paint, [mid, 1.13, 0.], [len, 0.86, 2.17]);
        block(&mut glass, [mid, 2.05, 0.], [len - 0.08, 1.03, 2.06]);
        block(&mut cream, [mid, 1.56, 0.], [len, 0.09, 2.22]);
        block(&mut cream, [0., 2.66, 0.], [7.96, 0.22, 2.48]);
        block(&mut wood, [0., 2.86, 0.], [7.4, 0.26, 1.34]);
        block(&mut cream, [0., 3.04, 0.], [7.62, 0.12, 1.51]);
        for side in [-1., 1.] {
            block(&mut wood, [0., 0.45, side * 1.15], [7.1, 0.11, 0.36]);
            block(&mut paint, [side * 3.74, 1.1, 0.], [0.21, 0.86, 1.97]);
            block(&mut cream, [side * 3.74, 1.58, 0.], [0.22, 0.12, 2.12]);
            for i in 0..=5 {
                block(
                    &mut cream,
                    [mid + len * (i as f32 / 5. - 0.5), 2.05, side * 1.04],
                    [0.088, 1.03, 0.09],
                );
            }
            for end in [-1., 1.] {
                block(&mut wood, [end * 3.69, 2.04, side * 0.97], [0.1, 1.16, 0.1]);
                if end < 0. && kind != Kind::California {
                    continue;
                }
                let edge = mid + end * len / 2.;
                let x = (end * 3.57 + edge) / 2.;
                block(
                    &mut wood,
                    [x, 1.11, side * 0.72],
                    [(end * 3.57 - edge).abs(), 0.14, 0.51],
                );
                block(&mut cream, [x, 1.66, side * 1.04], [0.075, 1.85, 0.075]);
            }
        }
    } else {
        // A stepped sill and roof follow the incline with three glazed bays.
        for i in -1..=1 {
            let x = i as f32 * 2.51;
            let y = 0.19 * i as f32;
            block(&mut paint, [x, 1.12 + y * 0.5, 0.], [2.51, 1.08 + y, 2.23]);
            block(&mut cream, [x, 1.63 + y, 0.], [2.52, 0.13, 2.26]);
            block(&mut glass, [x, 2.19 + y, 0.], [2.48, 1.04, 2.15]);
            block(&mut paint, [x, 2.83 + y, 0.], [2.53, 0.32, 2.3]);
            block(&mut cream, [x, 3.04 + y, 0.], [2.55, 0.12, 2.36]);
            for side in [-1., 1.] {
                for dx in [-1.19, 0., 1.19] {
                    block(
                        &mut paint,
                        [x + dx, 2.21 + y, side * 1.08],
                        [0.1, 1.1, 0.12],
                    );
                }
            }
        }
    }
    let body = match kind {
        Kind::Funicular => [194, 42, 32],
        Kind::California => [125, 31, 39],
        Kind::Mason | Kind::Hyde => [31, 95, 69],
    };
    coloured_mesh([
        (paint, body),
        (cream, [249, 218, 154]),
        (iron, [45, 47, 49]),
        (wood, [133, 73, 38]),
        (glass, [30, 61, 79]),
        (lamps, [255, 246, 192]),
    ])
}
