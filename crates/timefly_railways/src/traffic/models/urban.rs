//! Rail contact is y=0 for both wheelsets and overhead hangers.
use super::{
    Car::{self, *},
    Model, Paint, block,
};
use crate::prelude::*;

pub(super) fn mesh(car: Car, engine: Car) -> Mesh {
    let mut p = Paint::default();
    let cab = car == engine;
    // Floor height, body half-width, cab rake, body and stripe colours.
    let (floor, w, rake, body, trim) = match engine {
        MetroCab => (0.95, 1.44, 0.08, [202, 211, 218], [32, 88, 166]),
        LightCab => (0.68, 1.28, 0.48, [247, 242, 222], [197, 39, 55]),
        MonoCab => (0.64, 1.34, 0.75, [240, 245, 250], [0, 136, 145]),
        HangingCab => (-3.42, 1.14, 0.32, [62, 170, 207], [255, 199, 48]),
        _ => unreachable!(),
    };
    let length = car.length();
    let half = length * 0.5 - 0.26;
    let front = if cab { half - rake } else { half };
    let mid = (front - half) * 0.5;
    let span = front + half;
    let roof = floor + 2.6;
    block(&mut p.body, [mid, floor + 1.3, 0.], [span, 2.6, w * 2.]);
    block(&mut p.body, [mid, roof + 0.06, 0.], [span, 0.13, w * 1.81]);
    block(
        &mut p.trim,
        [mid, floor + 0.83, 0.],
        [span, 0.26, 2. * w + 0.04],
    );
    // Flexible bellows between cars, with a continuous roof and sill line.
    block(
        &mut p.black,
        [-half - 0.13, floor + 1.27, 0.],
        [0.27, 2.43, 1.55 * w],
    );
    if cab {
        // The windscreen leans back from the lower front skirt to the roof.
        block(
            &mut p.trim,
            [front + rake * 0.5, floor + 0.53, 0.],
            [rake, 1.06, 1.94 * w],
        );
        p.glass.cuboid(
            Vec3::new(front + rake * 0.5 + 0.025, floor + 1.8, 0.),
            Vec3::new(0.12, rake.hypot(1.55), w * 1.89),
            Quat::from_rotation_z(rake.atan2(1.55)),
        );
        block(
            &mut p.light,
            [front + rake * 0.13 + 0.1, roof - 0.2, 0.],
            [0.08, 0.15, 0.9],
        );
        for sign in [-1., 1.] {
            let z = w * sign * 0.94;
            p.body.add(
                &[
                    Vec3::new(front, floor + 1., z),
                    Vec3::new(half, floor + 1., z),
                    Vec3::new(front, roof, z),
                ],
                if sign > 0. {
                    &[[0, 1, 2]]
                } else {
                    &[[0, 2, 1]]
                },
            );
            block(
                &mut p.light,
                [half + 0.02, floor + 0.58, z * 0.78],
                [0.08, 0.19, 0.36],
            );
        }
    } else {
        block(
            &mut p.black,
            [half + 0.13, floor + 1.27, 0.],
            [0.27, 2.43, 1.55 * w],
        );
    }
    let bays = if engine == MetroCab { 3 } else { 2 };
    let pitch = span / bays as f32;
    for i in 0..bays {
        let x = -half + (i as f32 + 0.5) * pitch;
        for sign in [-1., 1.] {
            let z = w * sign;
            block(&mut p.steel, [x, floor + 1.16, z], [1.48, 2.32, 0.08]);
            for side in [-1., 1.] {
                block(
                    &mut p.glass,
                    [x + side * 0.35, floor + 1.63, z * 1.04],
                    [0.54, 1.03, 0.04],
                );
                block(
                    &mut p.glass,
                    [x + side * (pitch * 0.25 + 0.35), floor + 1.63, z],
                    [pitch * 0.5 - 1.04, 1.12, 0.06],
                );
            }
        }
    }
    for x in [-length * 0.35, length * 0.35] {
        match engine {
            HangingCab => {
                // Roof-mounted carriers attach at the two route samples.
                block(&mut p.steel, [x, -0.38, 0.], [0.74, 0.76, 0.38]);
                block(&mut p.black, [x, -0.12, 0.], [1.57, 0.24, 0.66]);
                block(&mut p.trim, [x, roof + 0.18, 0.], [1.8, 0.21, 1.26]);
            }
            MonoCab => {
                // Rubber tyres and skirts run either side of the 0.88 m beam.
                block(&mut p.black, [x, 0.32, 0.], [1.95, 0.64, 1.45]);
                for z in [-0.92, 0.92] {
                    block(&mut p.steel, [x, -0.22, z], [1.6, 0.78, 0.66]);
                    block(&mut p.trim, [x, -0.02, z * 1.34], [2.42, 1.36, 0.16]);
                }
            }
            _ => {
                let radius = if engine == MetroCab { 0.41 } else { 0.32 };
                p.wheels(x - 0.83, radius, false);
                p.wheels(x + 0.83, radius, false);
                block(&mut p.steel, [x, floor - 0.18, 0.], [2.75, 0.4, 2.05]);
            }
        }
        if engine != HangingCab {
            block(
                &mut p.steel,
                [x * 0.65, roof + 0.23, 0.],
                [2.38, 0.24, 1.47],
            );
        }
    }
    p.finish(body, trim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carriages_clear_the_guideway_and_portal_legs() {
        for (engine, middle) in [(HangingCab, Hanging), (MonoCab, Mono)] {
            for car in [engine, middle] {
                let mesh = car.mesh(engine);
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    vertices
                        .iter()
                        .all(|p| Vec3::from_array(*p).is_finite() && p[2].abs() < 1.8)
                );
                assert!(vertices.iter().any(|p| p[1].abs() < 0.001));
                if engine == HangingCab {
                    assert!(vertices.iter().all(|p| (-4.0..=0.0).contains(&p[1])));
                    assert!(vertices.iter().any(|p| p[1] < -3.));
                } else {
                    assert!(vertices.iter().any(|p| p[1] < -0.5));
                    let (triangles, remainder) = vertices.as_chunks::<3>();
                    assert!(remainder.is_empty());
                    for triangle in triangles {
                        assert!(
                            triangle.iter().all(|p| p[1] >= 0.)
                                || triangle.iter().all(|p| p[2] > 0.44)
                                || triangle.iter().all(|p| p[2] < -0.44)
                        );
                    }
                }
            }
        }
    }
}
