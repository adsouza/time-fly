//! Radio reflectors, Kansai terminal, and reclaimed shores.

use crate::models::{Lod, Model};
use crate::parts::{battered, face, lathe, slab, solid, wire};
use crate::prelude::*;
use std::f32::consts::TAU;
use timefly_core::landmarks::params::modern::Reflector;
use timefly_core::landmarks::params::sites::ReclaimedShores;

const METAL: [u8; 3] = [184, 194, 199];
const STEEL: [u8; 3] = [96, 106, 112];
const TRIM: [u8; 3] = [195, 187, 169];

fn ring_point(r: f32, y: f32, a: f32) -> Vec3 {
    Vec3::new(r * a.cos(), y, r * a.sin())
}

fn resolution(lod: Lod, full: usize, mid: usize, far: usize) -> usize {
    match lod {
        Lod::Full => full,
        Lod::Mid => mid,
        Lod::Far => far,
    }
}

#[allow(clippy::too_many_arguments)] // Three position axes and the measured dimensions.
fn cuboid(
    m: &mut Model,
    col: [u8; 3],
    x: f32,
    z: f32,
    bottom: f32,
    top: f32,
    length: f32,
    width: f32,
) {
    solid(
        m,
        col,
        Vec3::new(x, (bottom + top) / 2., z),
        Vec3::new(length, top - bottom, width),
    );
}

/// The concave reflector, support towers and receiver suspension. Arecibo's failed
/// suspension tore a swath of aluminium panels out as the platform fell in 2020.
pub fn reflector(p: &Reflector, lod: Lod) -> Option<Model> {
    let (r, sag, cabin) = (p.radius_m, p.sag_m, p.focus_m);
    let towers = p.towers as usize;
    let broken = p.collapsed;
    let mut m = Model::default();
    let sectors = resolution(lod, 72, 48, 24);
    let rings = resolution(lod, 16, 10, 6);
    let at = |k: usize, j: usize| {
        let u = k as f32 / rings as f32;
        // Spherical cap meeting the rim at sag above the vertex.
        let sphere = (r * r + sag * sag) / (2. * sag);
        ring_point(
            u * r,
            1. + sphere - (sphere * sphere - u * u * r * r).sqrt(),
            TAU * j as f32 / sectors as f32,
        )
    };
    // Individual aluminium panels have a front and a back. Join the outermost
    // ring to its backing so the reflector is a hollow shell when seen from below.
    let mut panels: [crate::geometry::Builder; 3] = Default::default();
    let mut backing = crate::geometry::Builder::default();
    let mut seams = crate::geometry::Builder::default();
    let thickness = Vec3::Y * 0.7;
    for k in 0..rings {
        for j in 0..sectors {
            let vertices = [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)];
            let damaged = broken
                && ((j * 16 / sectors == 4 && k < rings * 4 / 5)
                    || (j * 16 / sectors == 5 && k < rings / 2));
            let panel = if damaged {
                2
            } else {
                usize::from((k + j / 3).is_multiple_of(4))
            };
            let corners = if k == 0 { 3 } else { 4 };
            face(&mut panels[panel], &vertices[..corners], Vec3::Y);
            let under = vertices.map(|v| v - thickness);
            face(&mut backing, &under[..corners], Vec3::NEG_Y);
            if k + 1 == rings {
                let radial = (vertices[1] + vertices[2]).xz();
                face(
                    &mut backing,
                    &[vertices[1], vertices[2], under[2], under[1]],
                    Vec3::new(radial.x, 0., radial.y),
                );
            }
            if lod == Lod::Full && j % 3 == 0 {
                wire(
                    &mut seams,
                    vertices[0] + Vec3::Y * 0.3,
                    vertices[1] + Vec3::Y * 0.3,
                    0.25,
                );
            }
        }
    }
    for (mesh, colour) in panels.iter().zip([METAL, [202, 210, 212], [93, 87, 71]]) {
        m.part(colour).append_with(mesh, |v| v);
    }
    let steel = m.part(STEEL);
    steel.append_with(&backing, |v| v);
    steel.append_with(&seams, |v| v);
    // Collision follows the hollow surface in tiles instead of filling the bowl to its rim.
    let step = r / 14.;
    for x in -14..=14 {
        for z in -14..=14 {
            let u = Vec2::new(x as f32, z as f32) * step;
            if u.length() > r {
                continue;
            }
            let sphere = (r * r + sag * sag) / (2. * sag);
            let y = 1. + sphere - (sphere * sphere - u.length_squared()).sqrt();
            m.collide(Vec3::new(u.x, y - 1., u.y), Vec3::new(step, 2., step));
        }
    }
    let cabin_r = if towers == 3 { 14. } else { 5. };
    let feet: Vec<[f32; 2]> = match p.tower_sites_m.as_slice() {
        [] => (0..towers)
            .map(|j| {
                ring_point(r * 1.07, 0., TAU * j as f32 / towers as f32 + 0.27)
                    .xz()
                    .to_array()
            })
            .collect(),
        sites => sites.to_vec(),
    };
    if feet.len() != towers {
        return None;
    }
    for [x, z] in feet {
        let angle = z.atan2(x);
        let foot = Vec3::new(x, 0., z);
        let top = Vec3::new(foot.x, cabin + if broken { -20. } else { 34. }, foot.z);
        battered(
            &mut m,
            STEEL,
            foot.xz(),
            (-1., Vec2::splat(9.)),
            (top.y, Vec2::splat(4.)),
        );
        if !broken {
            let end = ring_point(cabin_r, cabin, angle);
            for k in 0..8 {
                let point = |t: f32| top.lerp(end, t) - Vec3::Y * (18. * t * (1. - t));
                wire(
                    m.part(STEEL),
                    point(k as f32 / 8.),
                    point((k + 1) as f32 / 8.),
                    resolution(lod, 5, 8, 12) as f32 / 10.,
                );
            }
        }
    }
    let y = if broken { 4. } else { cabin };
    lathe(
        m.part(STEEL),
        Vec2::ZERO,
        &[
            (cabin_r * 0.6, y - 3.),
            (cabin_r, y),
            (cabin_r * 0.75, y + 5.),
        ],
        if towers == 3 { 3 } else { 8 },
        0.27,
    );
    m.collide(
        Vec3::new(0., y + 1., 0.),
        Vec3::new(cabin_r * 1.5, 8., cabin_r * 1.5),
    );
    if p.gregorian && !broken {
        lathe(
            m.part(METAL),
            Vec2::new(6., 0.),
            &[(7., y), (8., y - 6.), (6., y - 11.), (2., y - 14.)],
            16,
            0.,
        );
    }
    Some(m)
}

/// The long airside wing dips toward its ends. A curved stainless roof shelters the
/// deeper central departures hall beside the wing.
pub fn terminal(lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let n = resolution(lod, 44, 26, 14);
    for i in 0..n {
        let x = -830. + 1660. * (i as f32 + 0.5) / n as f32;
        let h = 12. + 13. * (1. - (x / 830.).powi(2));
        cuboid(
            &mut m,
            [100, 135, 145],
            x,
            0.,
            -1.,
            h,
            1660. / n as f32,
            43.,
        );
        let roof = [
            Vec2::new(-24., h - 0.5),
            Vec2::new(-15., h + 2.),
            Vec2::new(1., h + 3.8),
            Vec2::new(16., h + 2.),
            Vec2::new(24., h - 0.5),
        ];
        slab(
            m.part(METAL),
            x - 830. / n as f32,
            x + 830. / n as f32,
            &roof,
        );
        if lod == Lod::Full && i % 2 == 0 {
            cuboid(&mut m, TRIM, x, -35., 4., 8., 5., 28.);
        }
    }
    cuboid(&mut m, [105, 139, 148], 0., 81., -1., 24., 310., 125.);
    let roof = [
        Vec2::new(17., 23.5),
        Vec2::new(37., 29.),
        Vec2::new(62., 35.),
        Vec2::new(84., 36.),
        Vec2::new(110., 31.),
        Vec2::new(149., 24.),
    ];
    slab(m.part(METAL), -158., 158., &roof);
    Some(m)
}

/// Cover a horizontal surface using the even-odd intersection rule across its
/// rings. This preserves open channels and the hollow centre of a mine apron.
fn collide_platform(m: &mut Model, rings: &[&[Vec2]], y: f32, spacing: f32) {
    let outer = rings[0];
    let min = outer.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max = outer.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let strips = ((max - min) / spacing).ceil().max(1.);
    let dx = (max - min) / strips;
    for i in 0..strips as usize {
        let x = min + (i as f32 + 0.5) * dx;
        let mut zs = Vec::new();
        for ring in rings {
            for j in 0..ring.len() {
                let (a, b) = (ring[j], ring[(j + 1) % ring.len()]);
                if (a.x > x) != (b.x > x) {
                    zs.push(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x));
                }
            }
        }
        zs.sort_by(f32::total_cmp);
        for &[a, b] in zs.as_chunks::<2>().0 {
            m.collide(Vec3::new(x, y - 2., (a + b) / 2.), Vec3::new(dx, 4., b - a));
        }
    }
}

pub fn shores(p: &ReclaimedShores, _lod: Lod) -> Option<Model> {
    let site = p.site.as_str();
    let data = match site {
        "the-world" => timefly_core::packed::text("landmarks/sites/the-world.json"),
        "kansai" => include_str!("../../../data/landmarks/sites/kansai.json"),
        _ => return None,
    };
    let polys: Vec<Vec<[f32; 2]>> = serde_json::from_str(data).ok()?;
    let mut m = Model::default();
    let count = p.count.map_or(polys.len(), |n| n as usize);
    for pts in polys.into_iter().take(count) {
        let ring: Vec<Vec2> = pts.into_iter().map(Vec2::from).collect();
        let y = 2.0;
        let surface = if site == "the-world" {
            [222, 196, 146]
        } else {
            [163, 156, 132]
        };
        super::parts::prism(m.part(surface), &ring, -3., y, false);
        collide_platform(&mut m, &[&ring], y, 28.);
    }
    Some(m)
}
