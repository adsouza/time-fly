//! Dated stepped monuments, drystone walls and earth figures. An outline includes
//! its openings and the distance from each vertex to its edge, for a rounded bank.
use super::castles::{GOLD, PALE, STONE, block, round, segment, taper};
use super::models::{Lod, Model, jitter, num, text};
use super::pagan::GroundGrid;
use super::parts::face;
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::f32::consts::TAU;

#[derive(Deserialize)]
struct Surface {
    points: Vec<[f32; 3]>,
    triangles: Vec<[usize; 3]>,
}
#[derive(Deserialize)]
struct Outline {
    outline: Vec<Vec<[f32; 2]>>,
    near: Surface,
    far: Surface,
}
fn mapped(m: &mut Model, params: &Map<String, Value>, site: &str, h: f32, lod: Lod) -> Option<()> {
    let data = match site {
        "serpent" => include_str!("../../assets/landmarks/serpent-outline.json"),
        "zimbabwe" => include_str!("../../assets/landmarks/zimbabwe-outline.json"),
        _ => return None,
    };
    let shape: Outline = serde_json::from_str(data).ok()?;
    let grid: Option<GroundGrid> = params
        .get("ground_grid_m")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .ok()?;
    let base = |x: f32, z: f32| grid.as_ref().map_or(0., |g| g.at(x, z));
    let relief = |x: f32, z: f32, inset: f32| match site {
        "serpent" => 0.32 + h * (1. - (-inset * 0.68).exp()),
        // The largest standing portions of the circuit are on the southeast.
        "zimbabwe" => h * (0.66 + 0.003 * (z - x)).clamp(0.37, 1.),
        _ => h,
    };
    let surface = if lod == Lod::Far {
        &shape.far
    } else {
        &shape.near
    };
    let colour = if site == "serpent" {
        [110, 139, 74]
    } else {
        [142, 132, 111]
    };
    let top = m.part(colour);
    for tri in &surface.triangles {
        let corners = tri.map(|i| {
            let [x, z, d] = surface.points[i];
            Vec3::new(x, base(x, z) + relief(x, z, d), z)
        });
        face(top, &corners, Vec3::Y);
        let foot = corners.map(|p| Vec3::new(p.x, base(p.x, p.z) - 0.15, p.z));
        face(top, &foot, Vec3::NEG_Y);
    }
    for ring in &shape.outline {
        let area: f32 = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        let inside = if std::ptr::eq(ring, &shape.outline[0]) {
            1.
        } else {
            -1.
        };
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let v = |[x, z]: [f32; 2], up: bool| {
                Vec3::new(x, base(x, z) + if up { relief(x, z, 0.) } else { -0.15 }, z)
            };
            let out = Vec3::new(b[1] - a[1], 0., a[0] - b[0]) * area.signum() * inside;
            face(
                top,
                &[v(a, false), v(b, false), v(b, true), v(a, true)],
                out,
            );
        }
    }
    if site == "zimbabwe" && lod == Lod::Full {
        let ring = &shape.outline[0];
        let area: f32 = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        // The mortarless granite is laid in narrow, staggered courses. On the
        // southeast crown the diagonal facing stones form a herringbone band.
        for (shade, colour) in [
            [148, 138, 118],
            [156, 145, 123],
            [133, 124, 108],
            [165, 152, 128],
        ]
        .into_iter()
        .enumerate()
        {
            let stones = m.part(colour);
            for (span, (a, b)) in ring.iter().zip(ring.iter().cycle().skip(1)).enumerate() {
                let a = Vec2::from_array(*a);
                let b = Vec2::from_array(*b);
                let delta = b - a;
                let out = -delta.perp().normalize_or_zero() * area.signum();
                let count = (delta.length() / 1.1).ceil() as usize;
                let top = relief(a.x, a.y, 0.).min(relief(b.x, b.y, 0.));
                let rows = (top / 0.32).floor() as usize;
                for row in 0..rows {
                    for i in 0..=count {
                        if (7 * span + 13 * row + 17 * i + i * row) % 4 != shade {
                            continue;
                        }
                        let shift = (row % 2) as f32 * 0.5;
                        let t0 = ((i as f32 - shift + 0.035) / count as f32).clamp(0., 1.);
                        let t1 = ((i as f32 + 0.965 - shift) / count as f32).clamp(0., 1.);
                        if t0 >= t1 {
                            continue;
                        }
                        let x = a.lerp(b, t0) + out * 0.025;
                        let z = a.lerp(b, t1) + out * 0.025;
                        let y = 0.04 + row as f32 * 0.32;
                        let chevron = a.x < 5. && a.y > 7. && row + 5 >= rows && row + 2 < rows;
                        let dip = if chevron {
                            if i % 2 == 0 { 0.19 } else { -0.19 }
                        } else {
                            0.
                        };
                        let v = |p: Vec2, height: f32| Vec3::new(p.x, base(p.x, p.y) + height, p.y);
                        face(
                            stones,
                            &[v(x, y), v(z, y + dip), v(z, y + 0.25 + dip), v(x, y + 0.25)],
                            Vec3::new(out.x, 0., out.y),
                        );
                    }
                }
            }
        }
    }
    for t in &surface.triangles {
        let pts = t.map(|i| Vec3::from_array(surface.points[i]));
        let lo = pts[0].min(pts[1]).min(pts[2]);
        let hi = pts[0].max(pts[1]).max(pts[2]);
        let middle = (lo + hi) * 0.5;
        let y = base(middle.x, middle.y);
        let height = relief(middle.x, middle.y, middle.z);
        // Contract cells on a contour so collision does not bridge a narrow opening.
        m.collide(
            Vec3::new(middle.x, y + height * 0.5, middle.y),
            Vec3::new((hi.x - lo.x) * 0.80, height, (hi.y - lo.y) * 0.80),
        );
    }
    Some(())
}
fn zimbabwe(m: &mut Model, lod: Lod, phase: &str) {
    let centre = Vec2::new(-33.3, 16.);
    let n = if lod == Lod::Far { 10 } else { 24 };
    round(
        m,
        STONE,
        centre,
        &[(2.95, 0.), (2.70, 3.), (2.25, 6.5), (1.25, 10.5)],
        n,
    );
    if lod == Lod::Full {
        for i in 0..19 {
            let y = i as f32 * 0.51 + 0.7;
            let r = 2.94 - y * 0.14;
            round(
                m,
                jitter(STONE, i, 6),
                centre,
                &[(r, y), (r - 0.04, y + 0.11)],
                n,
            );
        }
    }
    // The inner wall sweeps round the conical tower, leaving the parallel passage open.
    for i in 0..18 {
        let point = |k: usize| {
            let a = TAU * (0.51 + k as f32 * 0.022);
            Vec2::new(a.cos() * 33., a.sin() * 32.)
        };
        segment(m, STONE, point(i), point(i + 1), 0., 4.1, 1.7);
    }
    if phase == "occupied" {
        for q in [
            Vec2::new(8., 7.),
            Vec2::new(14., -10.),
            Vec2::new(-10., -8.),
        ] {
            round(m, [166, 114, 77], q, &[(3.4, 0.), (3.4, 2.4)], 12);
            round(m, [129, 111, 71], q, &[(4.0, 2.35), (0.1, 5.2)], 12);
        }
    }
}
fn djoser(m: &mut Model, lod: Lod, phase: &str) {
    let n = if phase == "mastaba" { 1 } else { 6 };
    let core = phase == "weathered" || phase == "conserved";
    let r = Vec2::new(121., 109.);
    let h = if core { 60. } else { 62.5 };
    for level in 0..n {
        let t = level as f32 / 6.;
        let b = r * (1. - 0.85 * t);
        let y = t * h;
        let dy = h / 6.;
        let courses = if lod == Lod::Full { 8 } else { 1 };
        for i in 0..courses {
            let f = i as f32 / courses as f32;
            let g = (i + 1) as f32 / courses as f32;
            let width = |v: f32| b - Vec2::splat(4.2 * v);
            let c = if core {
                [187, 163, 123]
            } else {
                [223, 208, 174]
            };
            taper(
                m,
                jitter(c, (level * 13 + i) as u32, if core { 8 } else { 3 }),
                Vec2::ZERO,
                y + dy * f,
                y + dy * g,
                width(f),
                width(g),
            );
        }
    }
}
fn enclosure(m: &mut Model, lod: Lod, ruin: bool) {
    let dim = Vec2::new(540., 276.);
    let colour = [201, 184, 149];
    let h = if ruin { 2.4 } else { 10.4 };
    for sign in [-1., 1.] {
        block(
            m,
            colour,
            Vec2::Y * sign * (dim.y / 2. - 2.5),
            0.,
            h,
            Vec2::new(dim.x, 5.),
        );
        block(
            m,
            colour,
            Vec2::X * sign * (dim.x / 2. - 2.5),
            0.,
            h,
            Vec2::new(5., dim.y - 10.),
        );
        if lod == Lod::Full {
            for i in 1..85 {
                let x = dim.x * (i as f32 / 85. - 0.5);
                block(
                    m,
                    PALE,
                    Vec2::new(x, sign * (dim.y / 2. - 1.3)),
                    0.,
                    h + 0.3,
                    Vec2::new(2.3, 3.),
                );
            }
        }
    }
    // Rows of dummy chapels beside the Heb-Sed court, southeast of the pyramid.
    for side in [-1., 1.] {
        for i in 0..8 {
            let p = Vec2::new(-120. + i as f32 * 11., 77. + side * 12.);
            taper(
                m,
                colour,
                p,
                0.,
                if ruin { 1.9 } else { 6.2 },
                Vec2::new(8., 8.),
                Vec2::new(7.2, 6.),
            );
        }
    }
}
/// A grassed, eroded adobe mass retains its broad base but loses the sharp
/// corners and continuous painted ledges of the occupied pyramid.
fn cholula_hill(m: &mut Model, lod: Lod) {
    let profile = [
        (1., -0.5),
        (0.90, 2.1),
        (0.77, 8.5),
        (0.62, 21.0),
        (0.47, 38.0),
        (0.33, 52.5),
        (0.20, 61.0),
        (0.135, 64.0),
    ];
    let boundary = |angle: f32| {
        let x = angle.cos().abs();
        let z = angle.sin().abs();
        let square = (x.powi(4) + z.powi(4)).powf(-0.25);
        194. * square * (0.966 + 0.025 * (3. * angle + 0.3).sin() + 0.009 * (7. * angle).cos())
    };
    let at = |angle: f32, ratio: f32, h: f32| {
        let r = ratio * boundary(angle);
        Vec3::new(angle.cos() * r, h, angle.sin() * r)
    };
    let height = |p: Vec2| {
        let ratio = p.length() / boundary(p.y.atan2(p.x));
        for band in profile.windows(2) {
            let [(outer, lo), (inner, hi)] = [band[0], band[1]];
            if ratio >= inner {
                return lo + (hi - lo) * ((outer - ratio) / (outer - inner)).clamp(0., 1.);
            }
        }
        64.
    };
    let n = match lod {
        Lod::Full => 64,
        Lod::Mid => 32,
        Lod::Far => 20,
    };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let b = TAU * (i + 1) as f32 / n as f32;
        for (band, pair) in profile.windows(2).enumerate() {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            let c = jitter([111, 130, 76], (i / 3 + band) as u32, 2);
            face(
                m.part(c),
                &[at(a, r0, y0), at(b, r0, y0), at(b, r1, y1), at(a, r1, y1)],
                Vec3::Y,
            );
        }
        face(
            m.part([124, 137, 83]),
            &[Vec3::Y * 64., at(a, 0.135, 64.), at(b, 0.135, 64.)],
            Vec3::Y,
        );
        face(
            m.part([142, 119, 83]),
            &[Vec3::Y * (-0.5), at(a, 1., -0.5), at(b, 1., -0.5)],
            Vec3::NEG_Y,
        );
    }
    let cell = 9.;
    for x in -22..=22 {
        for z in -22..=22 {
            let p = Vec2::new(x as f32, z as f32) * cell;
            let top = height(p);
            if top > 0. {
                m.collide(Vec3::new(p.x, top * 0.5, p.y), Vec3::new(cell, top, cell));
            }
        }
    }
    if lod != Lod::Far {
        for i in 0..67 {
            let angle = i as f32 * 2.39996;
            let ratio = 0.24 + 0.66 * ((i * 31 % 67) as f32 / 66.);
            let p = Vec2::new(angle.cos(), angle.sin()) * (ratio * boundary(angle));
            let y = height(p);
            let h = 4.5 + (i % 7) as f32 * 0.85;
            block(m, [107, 86, 62], p, y - 0.7, y + h * 0.7, Vec2::splat(0.42));
            round(
                m,
                jitter([75, 107, 62], i as u32, 8),
                p,
                &[
                    (0.6, y + h * 0.45),
                    (h * 0.36, y + h * 0.63),
                    (h * 0.39, y + h * 0.83),
                    (0.55, y + h),
                ],
                8,
            );
        }
    }
}
fn cholula(m: &mut Model, lod: Lod, phase: &str) {
    let mound = matches!(phase, "overgrown" | "chapel" | "church");
    let early = phase == "early";
    let levels = if early { 3 } else { 5 };
    let dims = if early {
        Vec2::splat(125.)
    } else {
        Vec2::splat(400.)
    };
    let h = if early { 18. } else { 64. };
    if mound {
        cholula_hill(m, lod);
    } else {
        for level in 0..levels {
            let t = level as f32 / levels as f32;
            let u = (level + 1) as f32 / levels as f32;
            let a = dims * (1. - 0.87 * t);
            let b = dims * (1. - 0.87 * u);
            let y = h * t;
            let next = h * u;
            taper(
                m,
                [178, 107, 76],
                Vec2::ZERO,
                y,
                next - 1.,
                a,
                b + Vec2::splat(6.),
            );
            block(m, PALE, Vec2::ZERO, next - 1., next, b + Vec2::splat(6.));
        }
    }
    if phase == "chapel" || phase == "church" {
        let ornate = phase == "church";
        let size = if ornate {
            Vec2::new(33., 12.)
        } else {
            Vec2::new(12., 7.)
        };
        block(
            m,
            [214, 162, 66],
            Vec2::ZERO,
            h,
            h + if ornate { 9. } else { 5. },
            size,
        );
        taper(
            m,
            [173, 90, 66],
            Vec2::ZERO,
            h + if ornate { 9. } else { 5. },
            h + if ornate { 12. } else { 7. },
            size,
            Vec2::new(size.x, 1.),
        );
        if ornate {
            round(
                m,
                [218, 170, 58],
                Vec2::new(5., 0.),
                &[(5., h + 8.), (5., h + 12.), (4., h + 14.), (1.0, h + 17.)],
                16,
            );
            if lod != Lod::Far {
                block(
                    m,
                    [85, 64, 48],
                    Vec2::new(-16.55, 0.),
                    h,
                    h + 4.3,
                    Vec2::new(0.22, 2.6),
                );
                for sign in [-1., 1.] {
                    block(
                        m,
                        PALE,
                        Vec2::new(-16.64, sign * 2.35),
                        h,
                        h + 7.4,
                        Vec2::new(0.4, 0.48),
                    );
                }
                round(
                    m,
                    GOLD,
                    Vec2::new(5., 0.),
                    &[(0.65, h + 17.), (0.46, h + 18.4), (0.12, h + 18.9)],
                    8,
                );
            }
            for z in [-5., 5.] {
                let p = Vec2::new(-14., z);
                block(m, [232, 188, 100], p, h, h + 14., Vec2::splat(4.));
                for sign in [-1., 1.] {
                    block(
                        m,
                        [91, 73, 56],
                        p + Vec2::X * sign * 2.02,
                        h + 10.3,
                        h + 13.0,
                        Vec2::new(0.2, 1.55),
                    );
                }
                round(
                    m,
                    PALE,
                    p,
                    &[(2.1, h + 14.), (1.7, h + 17.), (0.3, h + 20.)],
                    8,
                );
            }
        }
    }
    if lod == Lod::Full && !mound {
        let n = if early { 27 } else { 84 };
        for i in 0..n {
            let t = i as f32 / n as f32;
            let q = Vec2::X * dims.x * (0.5 - t * 0.44);
            block(
                m,
                [204, 166, 125],
                q,
                0.,
                h * (i + 1) as f32 / n as f32,
                Vec2::new(dims.x * 0.44 / n as f32, if early { 8. } else { 18. }),
            );
        }
    }
}
fn tikal_plaza(m: &mut Model, lod: Lod, phase: &str) {
    let floor = if phase == "paved" {
        [199, 170, 131]
    } else {
        [102, 126, 78]
    };
    // The North Acropolis is on +x. The Great Plaza is wider east–west.
    block(m, floor, Vec2::ZERO, 0., 0.61, Vec2::new(65.6, 74.9));
    // Plain limestone backs, carved central panels and round altars stand in
    // front of the North Acropolis. The counting and spacing are schematic.
    for i in 0..9 {
        let p = Vec2::new(29. + (i as f32 * 2.4).sin(), (i as f32 - 4.) * 6.3);
        let h = if i % 3 == 0 { 3.6 } else { 2.65 };
        taper(
            m,
            [158, 148, 118],
            p,
            0.61,
            h,
            Vec2::new(0.78, 1.6),
            Vec2::new(0.63, 1.43),
        );
        if lod != Lod::Far {
            block(
                m,
                [142, 130, 102],
                p - Vec2::X * 0.37,
                1.25,
                h - 0.3,
                Vec2::new(0.18, 0.84),
            );
            round(
                m,
                [176, 160, 128],
                p - Vec2::X * 2.25,
                &[(0.90, 0.61), (0.90, 1.0)],
                12,
            );
        }
    }
    if phase == "overgrown" {
        for i in 0..17 {
            let x = ((i * 23 % 67) as f32 - 33.) * 0.91;
            let z = ((i * 17 % 49) as f32 - 24.) * 0.94;
            let p = Vec2::new(x, z);
            let h = 6.3 + (i % 5) as f32 * 1.4;
            block(m, [100, 79, 58], p, 0.61, h * 0.74, Vec2::splat(0.42));
            round(
                m,
                jitter([62, 108, 68], i as u32, 9),
                p,
                &[
                    (0.4, h * 0.49),
                    (2.8, h * 0.65),
                    (3.35, h * 0.82),
                    (1.3, h),
                    (0.2, h * 1.06),
                ],
                8,
            );
        }
    }
}
pub fn build(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = text(params, "site")?;
    let phase = text(params, "phase")?;
    let mut m = Model::default();
    match site {
        "tikal-plaza" => tikal_plaza(&mut m, lod, phase),
        "tikal" => {
            m = super::mesoamerica::talud_tablero(params.get("masonry")?.as_object()?, lod)?;
            let [base, top, length, width]: [f32; 4] =
                serde_json::from_value(params.get("roof_m")?.clone()).ok()?;
            let p = Vec2::new(-2., 0.);
            let d = Vec2::new(length, width);
            let stone = if phase == "plaster" {
                [185, 109, 82]
            } else {
                [164, 155, 128]
            };
            taper(&mut m, stone, p, base, top, d, d * Vec2::new(0.4, 0.75));
            if lod == Lod::Full {
                for z in [-0.30, 0., 0.30] {
                    block(
                        &mut m,
                        [84, 78, 62],
                        p + Vec2::new(length * 0.37, width * z),
                        base + (top - base) * 0.35,
                        base + (top - base) * 0.64,
                        Vec2::new(0.25, width * 0.12),
                    );
                }
            }
        }
        "hill-enclosure" => {
            for i in 0..31 {
                let at = |j: usize| {
                    let a = TAU * j as f32 / 32.;
                    Vec2::new(a.cos() * 42. + 3. * (3. * a).sin(), a.sin() * 28.)
                };
                segment(
                    &mut m,
                    STONE,
                    at(i),
                    at(i + 1),
                    0.,
                    if phase == "occupied" { 5.2 } else { 3.8 },
                    2.3,
                );
            }
        }
        "djoser" => djoser(&mut m, lod, phase),
        "saqqara" => enclosure(&mut m, lod, phase == "ruin"),
        "cholula" => cholula(&mut m, lod, phase),
        "serpent" | "zimbabwe" => {
            mapped(&mut m, params, site, num(params, "height_m")?, lod)?;
            if site == "zimbabwe" {
                zimbabwe(&mut m, lod, phase);
            }
        }
        _ => return None,
    }
    Some(m)
}
