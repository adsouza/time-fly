//! Göbekli Tepe's main excavation. Model +x is north, +z east. Enclosures B,
//! C and D form the early cluster. A is smaller and elongated to its south.
use super::models::{Lod, Model, jitter, text};
use super::parts::{face, solid};
use bevy::prelude::*;
use serde_json::{Map, Value};

const STONE: [u8; 3] = [199, 183, 154];
const SOIL: [u8; 3] = [144, 123, 89];
fn pillar(m: &mut Model, at: Vec2, height: f32, yaw: f32, lod: Lod) {
    let mut post = Model::default();
    for (y, h, l, w) in [(0.4, 0.8, 0.23, 0.13), (0.90, 0.20, 0.43, 0.15)] {
        solid(
            &mut post,
            STONE,
            Vec3::new(at.x, y * height, at.y),
            Vec3::new(l, h, w) * height,
        );
    }
    // Shallow arms and a belt on the broad face of the taller central monoliths.
    if lod == Lod::Full && height > 4. {
        let b = post.part([182, 164, 136]);
        for side in [-1., 1.] {
            b.cuboid(
                Vec3::new(
                    at.x + side * height * 0.078,
                    height * 0.44,
                    at.y + height * 0.066,
                ),
                Vec3::new(0.11, height * 0.25, 0.09),
                Quat::from_rotation_z(-side * 0.22),
            );
        }
        b.cuboid(
            Vec3::new(at.x, height * 0.28, at.y + height * 0.066),
            Vec3::new(height * 0.22, 0.16, 0.08),
            Quat::IDENTITY,
        );
    }
    m.extend_turned(post, at, yaw);
}

fn enclosure(m: &mut Model, c: Vec2, r: Vec2, n: usize, height: f32, excavated: bool, lod: Lod) {
    let wall_h = if excavated { 1.3 } else { 2.1 };
    let count = n * 2;
    let point = |i: usize| {
        let a = std::f32::consts::TAU * i as f32 / count as f32;
        c + r * Vec2::new(a.cos(), a.sin())
    };
    for i in 0..count {
        let (a, b) = (point(i), point(i + 1));
        let mid = (a + b) * 0.5;
        let angle = (b - a).to_angle();
        let mut wall = Model::default();
        let courses = if lod == Lod::Full { 3 } else { 1 };
        let rise = wall_h / courses as f32;
        for row in 0..courses {
            solid(
                &mut wall,
                jitter([167, 148, 119], (i + row) as u32, 8),
                Vec3::new(mid.x, (row as f32 + 0.5) * rise, mid.y),
                Vec3::new(a.distance(b), rise, 1.4 - row as f32 * 0.06),
            );
        }
        m.extend_turned(wall, mid, angle);
        if i % 2 == 0 {
            pillar(m, a, height * 0.57, angle, lod);
        }
    }
    for sign in [-1., 1.] {
        pillar(m, c + Vec2::new(0., sign * r.y * 0.25), height, 0., lod);
    }
}

/// Surface and collision use the same rectangular cells within each elliptic
/// strip. The shelter has open sides and the burial mound meets the pad at its edge.
fn covering(m: &mut Model, shelter: bool, lod: Lod) {
    let (length, width) = if shelter { (46., 35.) } else { (60., 46.) };
    let n = if lod == Lod::Far { 10 } else { 24 };
    let y = |u: f32, v: f32| {
        if shelter {
            9. + 3.5 * u * u - 2. * v * v
        } else {
            0.55 + 8. * (1. - u * u) * (1. - v * v)
        }
    };
    let at = |u: f32, v: f32| {
        Vec3::new(
            u * length,
            y(u, v),
            v * width * (1. - u * u).max(0.0001).sqrt(),
        )
    };
    let colour = if shelter { [218, 216, 201] } else { SOIL };
    for i in 0..n {
        let u = |k| 2. * k as f32 / n as f32 - 1.;
        for j in 0..n {
            let q = [
                at(u(i), u(j)),
                at(u(i + 1), u(j)),
                at(u(i + 1), u(j + 1)),
                at(u(i), u(j + 1)),
            ];
            let b = m.part(colour);
            face(b, &q, Vec3::Y);
            if shelter {
                face(b, &q, Vec3::NEG_Y);
            }
            let lo = q.iter().copied().reduce(Vec3::min).unwrap();
            let hi = q.iter().copied().reduce(Vec3::max).unwrap();
            let floor = if shelter { lo.y - 0.15 } else { 0. };
            m.collide(
                Vec3::new((lo.x + hi.x) / 2., (floor + hi.y) / 2., (lo.z + hi.z) / 2.),
                Vec3::new(hi.x - lo.x, hi.y - floor, hi.z - lo.z),
            );
        }
    }
    if shelter {
        for (u, v) in [
            (-0.8, -1.),
            (-0.8, 1.),
            (0., -1.),
            (0., 1.),
            (0.8, -1.),
            (0.8, 1.),
        ] {
            let p = at(u, v);
            solid(
                m,
                [97, 98, 94],
                Vec3::new(p.x, p.y / 2., p.z),
                Vec3::new(0.65, p.y, 0.65),
            );
        }
    }
}

pub fn enclosures(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let phase = text(params, "phase")?;
    let mut m = Model::default();
    if phase == "buried" {
        covering(&mut m, false, lod);
        return Some(m);
    }
    let excavated = matches!(phase, "dig" | "shelter");
    if !excavated && phase != "early" && phase != "late" {
        return None;
    }
    for (x, z, a, b, n, h) in [
        (-8., -9., 6., 5., 8, 3.6),
        (0., 10., 11., 10., 12, 4.8),
        (14., -8., 10., 9., 12, 5.5),
    ] {
        enclosure(
            &mut m,
            Vec2::new(x, z),
            Vec2::new(a, b),
            n,
            h,
            excavated,
            lod,
        );
    }
    if phase != "early" {
        enclosure(
            &mut m,
            Vec2::new(-21., 3.),
            Vec2::new(6., 4.),
            6,
            3.2,
            excavated,
            lod,
        );
    }
    if phase == "shelter" {
        covering(&mut m, true, lod);
    }
    Some(m)
}
