//! The Eye is cantilevered from the South Bank. Its spindle and A-frame stand still while
//! the triangular rim turns and the 32 enclosed cabins stay level outside it.
//! Dimensions and period: London Eye visitor history and the original Ingenia design account.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::models::{Collider, Lod, Model};

pub(super) const MODEL: &str = "london-eye";
const PODS: usize = 32;
const RIM: f32 = 60.0;
const POD_ORBIT: f32 = 62.5;
const HUB: Vec3 = Vec3::new(0.0, 70.35, 0.0);
const POD_HALF: Vec3 = Vec3::new(2.5, 2.15, 4.0);
const STEEL: [u8; 3] = [220, 223, 217];
const GLASS: [u8; 3] = [109, 149, 164];

#[derive(Component, Copy, Clone)]
pub(super) enum Motion {
    Rim,
    Pod(usize),
}

impl Motion {
    fn pose(self, phase: f32) -> Transform {
        match self {
            Motion::Rim => {
                Transform::from_translation(HUB).with_rotation(Quat::from_rotation_z(phase))
            }
            Motion::Pod(index) => Transform::from_translation(pod_position(index, phase)),
        }
    }
}

pub(super) fn phase(seconds: f64) -> f32 {
    (seconds.rem_euclid(1800.0) / 1800.0 * std::f64::consts::TAU) as f32
}

fn radial(angle: f32, radius: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    Vec3::new(cos * radius, sin * radius, 0.0)
}

fn pod_position(index: usize, phase: f32) -> Vec3 {
    HUB + radial(phase + TAU * index as f32 / PODS as f32, POD_ORBIT)
}

pub(super) fn pod_colliders(phase: f32) -> [Collider; PODS] {
    std::array::from_fn(|i| Collider {
        yaw: 0.,
        centre: pod_position(i, phase),
        half: POD_HALF,
    })
}

pub(super) fn animate(time: Res<Time<Virtual>>, mut moving: Query<(&Motion, &mut Transform)>) {
    let phase = phase(time.elapsed_secs_f64());
    for (motion, mut transform) in &mut moving {
        *transform = motion.pose(phase);
    }
}

fn collide_beam(model: &mut Model, start: Vec3, end: Vec3, radius: f32, pieces: usize) {
    let step = (end - start) / pieces as f32;
    for j in 0..pieces {
        model.collide(
            start + step * (j as f32 + 0.5),
            step.abs() + Vec3::splat(2.0 * radius),
        );
    }
}

pub(super) fn frame(lod: Lod) -> Model {
    let mut m = Model::default();
    let joint = HUB + Vec3::Z * 13.0;
    for sign in [-1.0, 1.0] {
        let foot = Vec3::new(sign * 25.0, 0.0, 23.0);
        m.part(STEEL).prism(foot, joint, 2.1);
        collide_beam(&mut m, foot, joint, 2.1, 14);
        if lod != Lod::Far {
            let anchor = Vec3::new(sign * 22.0, 0.0, 48.0);
            m.part([138, 145, 146]).prism(joint, anchor, 0.35);
        }
    }
    let spindle = HUB - Vec3::Z * 4.5;
    m.part(STEEL).prism(spindle, joint, 2.7);
    collide_beam(&mut m, spindle, joint, 2.7, 1);
    // Continuous narrow collision envelope round the rim leaves the wheel's centre flyable.
    for i in 0..96 {
        let end = |j: usize| HUB + radial(TAU * j as f32 / 96.0, RIM - 0.75);
        let (a, b) = (end(i), end(i + 1));
        m.collide((a + b) / 2.0, (a - b).abs() + Vec3::new(2.1, 2.1, 3.5));
    }
    let platform = Vec3::new(0.0, 4.6, 2.0);
    let deck = Vec3::new(34.0, 1.2, 15.0);
    m.part([145, 148, 148])
        .cuboid(platform, deck, Quat::IDENTITY);
    m.collide(platform, deck);
    for x in [-13., 13.] {
        for z in [-3., 7.] {
            m.part(STEEL)
                .prism(Vec3::new(x, -3., z), Vec3::new(x, 4.6, z), 0.8);
        }
    }
    m
}

fn rotor(lod: Lod, centre: Vec3) -> Model {
    let mut m = Model::default();
    let steel = m.part(STEEL);
    let sides = if lod == Lod::Far { 32 } else { 64 };
    let at = |i: usize, radius: f32, z: f32| {
        centre + radial(TAU * i as f32 / sides as f32, radius) + Vec3::Z * z
    };
    for i in 0..sides {
        if lod == Lod::Full {
            for z in [-1.5, 1.5] {
                steel.prism(at(i, RIM, z), at(i + 1, RIM, z), 0.32);
                steel.prism(at(i, RIM, z), at(i + 1, RIM - 2.1, 0.0), 0.17);
            }
            steel.prism(at(i, RIM - 2.1, 0.0), at(i + 1, RIM - 2.1, 0.0), 0.45);
        } else {
            steel.prism(at(i, RIM - 0.6, 0.0), at(i + 1, RIM - 0.6, 0.0), 1.0);
        }
    }
    let count = if lod == Lod::Far { 16 } else { 32 };
    for i in 0..count {
        let edge = centre + radial(TAU * i as f32 / count as f32, RIM - 1.);
        for z in [-3., 3.] {
            steel.prism(
                centre + Vec3::Z * z,
                edge,
                if lod == Lod::Full { 0.13 } else { 0.23 },
            );
        }
    }
    m
}

fn pod(centre: Vec3, lod: Lod) -> Model {
    let mut m = Model::default();
    let body = m.smooth_part(GLASS);
    // Cross sections around the long axis of the enclosed, glazed cabin.
    let sides = if lod == Lod::Full { 12 } else { 8 };
    let point = |angle: f32, scale: f32, z: f32| {
        centre
            + Vec3::new(
                POD_HALF.x * scale * angle.cos(),
                POD_HALF.y * scale * angle.sin(),
                z * POD_HALF.z,
            )
    };
    for &[(ra, za), (rb, zb)] in &[
        [(0.0, -1.0), (0.68, -0.83)],
        [(0.68, -0.83), (1.0, -0.43)],
        [(1.0, -0.43), (1.0, 0.43)],
        [(1.0, 0.43), (0.68, 0.83)],
        [(0.68, 0.83), (0.0, 1.0)],
    ] {
        for j in 0..sides {
            let a = TAU * j as f32 / sides as f32;
            let b = TAU * (j + 1) as f32 / sides as f32;
            let vertices = [
                point(a, ra, za),
                point(b, ra, za),
                point(b, rb, zb),
                point(a, rb, zb),
            ];
            if ra != 0.0 {
                body.add(&vertices, &[[0, 1, 2]]);
            }
            if rb != 0.0 {
                body.add(&vertices, &[[0, 2, 3]]);
            }
        }
    }
    if lod == Lod::Full {
        let ribs = m.part(STEEL);
        for z in [-0.43, 0.43] {
            for j in 0..sides {
                let a = TAU * j as f32 / sides as f32;
                let b = TAU * (j + 1) as f32 / sides as f32;
                ribs.prism(point(a, 1.0, z), point(b, 1.0, z), 0.1);
            }
        }
    }
    m
}

/// Complete initial pose used by model inspection and geospatial checks.
pub(super) fn build(lod: Lod) -> Model {
    let mut m = frame(lod);
    m.extend(rotor(lod, HUB));
    for i in 0..PODS {
        m.extend(pod(pod_position(i, 0.0), lod));
    }
    m.colliders.extend(pod_colliders(0.0));
    m
}

pub(super) fn moving_parts(
    lod: Lod,
    meshes: &mut Assets<Mesh>,
) -> Vec<(Motion, super::ColourMeshes)> {
    let mut cache = |m: Model| {
        m.meshes()
            .into_iter()
            .map(|(c, mesh)| (c, meshes.add(mesh)))
            .collect::<super::ColourMeshes>()
    };
    let mut parts = vec![(Motion::Rim, cache(rotor(lod, Vec3::ZERO)))];
    let capsule = cache(pod(Vec3::ZERO, lod));
    parts.extend((0..PODS).map(|i| (Motion::Pod(i), capsule.clone())));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_turns_once_in_thirty_minutes_with_level_capsules_and_matching_collision() {
        assert_eq!(phase(1800.0), phase(0.0));
        let quarter = phase(450.0);
        let rim = Motion::Rim.pose(quarter);
        let pod = Motion::Pod(0).pose(quarter);
        assert!((pod.translation - (HUB + Vec3::Y * POD_ORBIT)).length() < 1e-4);
        assert_eq!(pod.rotation, Quat::IDENTITY);
        assert!((rim.rotation * Vec3::X - Vec3::Y).length() < 1e-5);
        assert_eq!(pod_colliders(quarter)[0].centre, pod.translation);
        assert!((pod.translation.y + POD_HALF.y - 135.0).abs() < 0.01);
    }
}
