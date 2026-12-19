//! Representative modern elevated stock. The cab sits at +X. The trailing
//! cab is turned by the dispatcher, so all gangways meet at the couplers.
use super::{
    Car::{self, *},
    Model, Paint, block, taper,
};
use crate::prelude::*;

pub(super) fn mesh(car: Car, engine: Car) -> Mesh {
    let mut p = Paint::default();
    let cab = car == engine;
    let (w, doors, body, trim) = match engine {
        ChicagoCab => (1.29, 2, [207, 218, 225], [14, 91, 176]),
        NewYorkCab => (1.32, 3, [188, 196, 203], [227, 44, 51]),
        SkyTrainCab => (1.33, 3, [228, 233, 238], [255, 193, 20]),
        _ => unreachable!(),
    };
    let sky = engine == SkyTrainCab;
    let half = car.length() * 0.5 - 0.25;
    let front = half - if sky && cab { 0.84 } else { 0. };
    let mid = (front - half) * 0.5;
    let span = front + half;

    // Stainless shell, stepped roof and equipment between the bogies.
    block(&mut p.body, [mid, 2.2, 0.], [span, 2.5, 2. * w]);
    block(&mut p.body, [mid, 3.52, 0.], [span, 0.16, 1.85 * w]);
    block(&mut p.black, [0., 0.73, 0.], [span * 0.57, 0.46, 2.1]);
    for sign in [-1., 1.] {
        let x = sign * car.length() * 0.35;
        p.wheels(x - 0.78, 0.38, false);
        p.wheels(x + 0.78, 0.38, false);
        block(&mut p.steel, [x, 0.79, 0.], [2.65, 0.43, 2.16]);
        if sign < 0. || !cab {
            block(
                &mut p.black,
                [sign * (half + 0.125), 2.12, 0.],
                [0.25, 2.29, 1.96],
            );
        }
    }
    match engine {
        ChicagoCab => {
            // Corrugated lower panels, paired door bays and blue end caps.
            for y in [1.15, 1.33, 1.51, 1.69] {
                block(&mut p.steel, [0., y, 0.], [span, 0.055, 2. * w + 0.04]);
            }
            block(&mut p.trim, [0., 3.29, 0.], [span, 0.14, 2. * w + 0.04]);
            block(&mut p.steel, [0., 3.67, 0.], [5.4, 0.16, 1.65]);
            if cab {
                block(
                    &mut p.trim,
                    [half - 0.29, 2.22, 0.],
                    [0.74, 2.58, 2. * w + 0.06],
                );
                for z in [-0.84, 0.84] {
                    block(&mut p.glass, [half + 0.1, 2.51, z], [0.09, 1.22, 0.8]);
                    block(&mut p.light, [half + 0.1, 1.49, z], [0.1, 0.2, 0.46]);
                }
                block(&mut p.body, [half + 0.11, 2.14, 0.], [0.08, 2.28, 0.77]);
                block(&mut p.glass, [half + 0.16, 2.51, 0.], [0.06, 1.08, 0.61]);
                block(&mut p.light, [half + 0.11, 3.28, 0.], [0.09, 0.16, 1.52]);
            }
        }
        NewYorkCab => {
            // Flat black bonnet, silver end door and circular route display.
            for x in [-4.3, 4.3] {
                block(&mut p.steel, [x, 3.7, 0.], [3.7, 0.23, 1.74]);
            }
            if cab {
                block(&mut p.black, [half, 2.45, 0.], [0.16, 2.1, 2. * w + 0.02]);
                block(&mut p.body, [half + 0.09, 1.99, 0.], [0.11, 2.1, 0.84]);
                block(&mut p.glass, [half + 0.16, 2.47, 0.], [0.07, 1.04, 0.66]);
                for z in [-0.88, 0.88] {
                    block(&mut p.glass, [half + 0.09, 2.46, z], [0.06, 1.11, 0.73]);
                    let a = Vec3::new(half + 0.07, 1.63, z);
                    taper(&mut p.light, a, a + Vec3::X * 0.08, 0.14, 0.14);
                }
                let a = Vec3::new(half + 0.08, 3.25, 0.);
                taper(&mut p.trim, a, a + Vec3::X * 0.1, 0.21, 0.21);
            }
        }
        SkyTrainCab => {
            // Navy window band and skirt, gold belt, raked panoramic glass.
            block(&mut p.glass, [mid, 2.57, 0.], [span, 1.48, 2. * w + 0.04]);
            block(&mut p.glass, [mid, 1.1, 0.], [span, 0.36, 2. * w + 0.04]);
            block(&mut p.trim, [mid, 1.74, 0.], [span, 0.2, 2. * w + 0.05]);
            block(&mut p.steel, [mid, 3.64, 0.], [span * 0.85, 0.12, 1.35]);
            if cab {
                block(&mut p.glass, [front + 0.42, 1.32, 0.], [0.84, 0.8, w * 2.]);
                block(
                    &mut p.trim,
                    [front + 0.42, 1.74, 0.],
                    [0.91, 0.2, 2. * w + 0.05],
                );
                p.black.cuboid(
                    Vec3::new(front + 0.405, 2.69, 0.),
                    Vec3::new(0.12, 1.86, 2. * w),
                    Quat::from_rotation_z(0.84_f32.atan2(1.78)),
                );
                for sign in [-1., 1.] {
                    let z = sign * w;
                    p.glass.add(
                        &[
                            Vec3::new(front, 1.8, z),
                            Vec3::new(half, 1.8, z),
                            Vec3::new(front, 3.52, z),
                        ],
                        if sign > 0. {
                            &[[0, 1, 2]]
                        } else {
                            &[[0, 2, 1]]
                        },
                    );
                    block(&mut p.light, [half, 1.42, sign * 0.92], [0.1, 0.15, 0.53]);
                }
            }
        }
        _ => unreachable!(),
    }
    // Paired sliding leaves with separate panes, flanked by saloon windows.
    let pitch = (span - 1.6) / doors as f32;
    for i in 0..doors {
        let x = -half + 0.8 + (i as f32 + 0.5) * pitch;
        for sign in [-1., 1.] {
            let z = sign * w;
            for side in [-1., 1.] {
                let leaf = x + side * 0.39;
                block(&mut p.steel, [leaf, 2.13, z * 1.02], [0.75, 2.32, 0.08]);
                block(&mut p.glass, [leaf, 2.49, z * 1.06], [0.54, 1.06, 0.04]);
                let pane = if sky { &mut p.black } else { &mut p.glass };
                block(
                    pane,
                    [x + side * (pitch * 0.25 + 0.39), 2.49, z * 1.026],
                    [pitch * 0.5 - 1.04, 1.14, 0.04],
                );
            }
        }
    }
    p.finish(body, trim)
}
