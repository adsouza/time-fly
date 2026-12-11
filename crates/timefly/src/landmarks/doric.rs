//! The Parthenon's Doric peristyle. Columns survive independently of their
//! architraves, so the blast and later anastylosis open and close real gaps.
use super::models::{GROUND_TOP_M, Lod, Model, jitter, text};
use super::parts::{face, lathe, slab, solid};
use bevy::prelude::*;
use serde_json::{Map, Value};

const MARBLE: [u8; 3] = [218, 205, 178];
const WEATHERED: [u8; 3] = [196, 180, 153];
const FLOOR: f32 = 1.45;
const HEAD: f32 = FLOOR + 10.43;

fn column(m: &mut Model, c: Vec2, height: f32, lod: Lod, colour: [u8; 3]) {
    let top = FLOOR + height;
    let radius = |y: f32| 0.95 - 0.023 * y;
    if lod == Lod::Full {
        // Twenty Doric flutes meeting at arrises. Split at the drum joints.
        let drums = (height / 0.95).ceil() as u32;
        for d in 0..drums {
            let lo = height * d as f32 / drums as f32;
            let hi = height * (d + 1) as f32 / drums as f32;
            let b = m.part(jitter(colour, d, 3));
            let p = |i: usize, y: f32| {
                let a = std::f32::consts::TAU * i as f32 / 40.;
                let r = radius(y) * if i.is_multiple_of(2) { 1. } else { 0.94 };
                Vec3::new(c.x + r * a.cos(), FLOOR + y, c.y + r * a.sin())
            };
            for i in 0..40 {
                let a = p(i, lo);
                face(
                    b,
                    &[a, p(i + 1, lo), p(i + 1, hi), p(i, hi)],
                    a - Vec3::new(c.x, a.y, c.y),
                );
            }
        }
    } else {
        lathe(
            m.part(colour),
            c,
            &[(0.95, FLOOR), (radius(height), top)],
            if lod == Lod::Mid { 12 } else { 8 },
            0.,
        );
    }
    m.collide(
        Vec3::new(c.x, FLOOR + height * 0.5, c.y),
        Vec3::new(1.6, height, 1.6),
    );
    if height > 10. {
        lathe(
            m.part(colour),
            c,
            &[(0.72, top - 0.6), (1.01, top - 0.21)],
            12,
            0.,
        );
        solid(
            m,
            colour,
            Vec3::new(c.x, top - 0.11, c.y),
            Vec3::new(2.02, 0.22, 2.02),
        );
    } else if lod == Lod::Full {
        lathe(
            m.part(colour),
            c,
            &[(radius(height), top - 0.05), (radius(height), top)],
            20,
            0.,
        );
    }
}

fn entablature(m: &mut Model, a: Vec2, b: Vec2, colour: [u8; 3], lod: Lod) {
    let c = (a + b) * 0.5;
    let len = (a - b).abs();
    solid(
        m,
        colour,
        Vec3::new(c.x, HEAD + 0.85, c.y),
        Vec3::new(len.x.max(1.7), 1.7, len.y.max(1.7)),
    );
    if lod == Lod::Full {
        for k in 0..2 {
            let p = a.lerp(b, k as f32 * 0.5);
            m.part(WEATHERED).cuboid(
                Vec3::new(p.x, HEAD + 1.25, p.y),
                Vec3::new(
                    if len.x > 0. { 0.7 } else { 1.8 },
                    0.7,
                    if len.y > 0. { 0.7 } else { 1.8 },
                ),
                Quat::IDENTITY,
            );
        }
    }
}
fn gable(m: &mut Model, x: f32, length: f32, width: f32, base: f32, rise: f32, colour: [u8; 3]) {
    slab(
        m.part(colour),
        x - length / 2.,
        x + length / 2.,
        &[
            Vec2::new(-width / 2., base),
            Vec2::new(width / 2., base),
            Vec2::new(0., base + rise),
        ],
    );
    for i in 0..10 {
        let z = width * ((i as f32 + 0.5) / 10. - 0.5);
        let h = rise * (1. - (2. * z / width).abs());
        m.collide(
            Vec3::new(x, base + h / 2., z),
            Vec3::new(length, h, width / 10.),
        );
    }
}

pub fn temple(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let phase = text(params, "phase")?;
    let roofed = matches!(phase, "temple" | "church" | "mosque");
    let restored = matches!(phase, "balanos" | "modern");
    if !roofed && !restored && !matches!(phase, "blast" | "little_mosque" | "cleared") {
        return None;
    }
    let colour = if roofed { MARBLE } else { WEATHERED };
    let mut m = Model::default();
    let steps = [0., GROUND_TOP_M, (GROUND_TOP_M + FLOOR) / 2., FLOOR];
    for (i, step) in steps.windows(2).enumerate() {
        let inset = (2 - i) as f32 * 0.75;
        solid(
            &mut m,
            colour,
            Vec3::new(0., (step[0] + step[1]) / 2., 0.),
            Vec3::new(69.5 + inset, step[1] - step[0], 30.9 + inset),
        );
    }
    for sign in [-1., 1.] {
        let end = |j: usize| Vec2::new(sign * 33.4, 14.1 * (2. * j as f32 / 7. - 1.));
        for j in 0..8 {
            column(&mut m, end(j), 10.43, lod, colour);
            if j > 0 {
                entablature(&mut m, end(j - 1), end(j), colour, lod);
            }
        }
        let side = |i: usize| Vec2::new(33.4 * (i as f32 / 8. - 1.), sign * 14.1);
        let standing = |i| {
            roofed
                || !(5..=11).contains(&i)
                || (sign < 0. && restored)
                || (sign > 0. && phase == "modern" && i >= 9)
        };
        for i in 1..16 {
            let h = if standing(i) {
                10.43
            } else {
                1.1 + (i % 3) as f32 * 0.8
            };
            column(&mut m, side(i), h, lod, colour);
        }
        for i in 1..=16 {
            if standing(i - 1) && standing(i) {
                entablature(&mut m, side(i - 1), side(i), colour, lod);
            }
        }
    }
    let base = HEAD + 1.7;
    if roofed {
        solid(
            &mut m,
            MARBLE,
            Vec3::new(0., (FLOOR + base) / 2., 0.),
            Vec3::new(47., base - FLOOR, 19.),
        );
        let width = if phase == "temple" { 31. } else { 20. };
        gable(
            &mut m,
            0.,
            if phase == "temple" { 69.5 } else { 49. },
            width,
            base,
            3.4,
            [196, 174, 148],
        );
        if phase != "temple" {
            let c = Vec2::new(23.5, 0.);
            lathe(
                m.part(MARBLE),
                c,
                &[(4.5, FLOOR), (4.5, 9.), (0., 10.2)],
                16,
                0.,
            );
            m.collide(Vec3::new(c.x, 5., c.y), Vec3::new(8., 9., 8.));
        }
        if phase == "mosque" {
            let c = Vec2::new(-22., 8.);
            lathe(
                m.part(WEATHERED),
                c,
                &[(1.4, base), (1.1, 20.), (1.6, 20.4), (1., 21.), (0., 24.)],
                12,
                0.,
            );
            m.collide(
                Vec3::new(c.x, (24. + base) / 2., c.y),
                Vec3::new(2.2, 24. - base, 2.2),
            );
        }
    } else {
        // Open naos, patches of its side walls and the pediment over the western porch.
        for sign in [-1., 1.] {
            solid(
                &mut m,
                colour,
                Vec3::new(-16., 4., sign * 9.),
                Vec3::new(14., 5.1, 1.4),
            );
            solid(
                &mut m,
                colour,
                Vec3::new(11., 2.2, sign * 9.),
                Vec3::new(18., 1.5, 1.4),
            );
        }
        gable(&mut m, -33.4, 1.5, 28., base, 2.9, colour);
        if phase == "little_mosque" {
            let c = Vec2::new(4., 0.);
            solid(
                &mut m,
                [201, 186, 154],
                Vec3::new(c.x, 4.65, 0.),
                Vec3::new(12., 6.4, 12.),
            );
            lathe(
                m.part([146, 142, 131]),
                c,
                &[(6., 7.85), (5.5, 10.), (3.7, 12.1), (0., 13.)],
                16,
                0.,
            );
            m.collide(Vec3::new(c.x, 10., 0.), Vec3::new(9., 4.5, 9.));
        }
    }
    Some(m)
}
