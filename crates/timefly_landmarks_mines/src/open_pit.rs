//! Large open-pit excavations, in metres on the site's axes.

use crate::models::{Lod, Model};
use crate::parts::{face, solid, wire};
use crate::prelude::*;
use std::f32::consts::TAU;
use timefly_core::landmarks::params::modern::{OpenPit, PitRock};
use timefly_core::region::ground_feature::pit_level;

const METAL: [u8; 3] = [184, 194, 199];
const STEEL: [u8; 3] = [96, 106, 112];
const TRIM: [u8; 3] = [195, 187, 169];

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

/// The exposed rock follows the same bench function as the terrain and fly collision.
pub fn open_pit(p: &OpenPit, lod: Lod) -> Option<Model> {
    let [a, b, depth] = p.pit_m;
    if let Some(sheer) = p.sheer {
        return (a == b).then(|| super::old_pits::build([a, depth], sheer, lod));
    }
    let count = (depth / 15.).round().max(1.) as usize;
    let n = resolution(lod, 96, 64, 40);
    let copper = p.rock == Some(PitRock::Copper);
    let coal = p.rock == Some(PitRock::Lignite);
    let mut m = Model::default();
    let at = |u: f32, j: usize| {
        let t = TAU * j as f32 / n as f32;
        Vec3::new(a * u * t.cos(), pit_level(u, depth) + 1.3, b * u * t.sin())
    };
    let mut prev = 0.;
    for k in 0..=count {
        for f in [0., 0.52] {
            let radius = 0.12 + 0.84 * (k as f32 + f) / count as f32;
            if radius > 0.9601 {
                continue;
            }
            let earth = if coal {
                [[114, 92, 68], [153, 128, 96], [78, 70, 60]]
            } else if copper {
                [[179, 136, 103], [196, 162, 127], [142, 134, 115]]
            } else {
                [[143, 134, 125], [166, 155, 137], [117, 113, 110]]
            };
            let mesh = m.part(earth[(k + usize::from(f > 0.)) % 3]);
            for j in 0..n {
                let v = [
                    at(prev, j),
                    at(radius, j),
                    at(radius, j + 1),
                    at(prev, j + 1),
                ];
                if prev == 0. {
                    face(mesh, &v[..3], Vec3::Y);
                } else {
                    face(mesh, &v, Vec3::Y);
                }
            }
            prev = radius;
        }
    }
    // At Garzweiler, broad working platforms extend from the deep benches to the
    // traced stripping front. Survey rays give the outer edge in elliptical coordinates.
    let survey = p.work_radii.as_deref();
    if let Some(rays) = survey
        && (rays.len() < 3 || rays.iter().any(|v| !(v.is_finite() && *v >= 0.96)))
    {
        return None;
    }

    let at_rim = |j: usize| {
        let mut u = prev;
        if let Some(rays) = survey {
            let k = (j % n) * rays.len();
            let i = k / n;
            let t = (k % n) as f32 / n as f32;
            let radial = |i: usize| rays[i % rays.len()];
            u = radial(i) * (1. - t) + radial(i + 1) * t;
        }
        at(u, j)
    };
    if survey.is_some() {
        let mut rings = [Vec::with_capacity(n), Vec::with_capacity(n)];
        let sand = m.part([169, 148, 121]);
        for j in 0..n {
            let u = at(prev, j);
            let v = at(prev, j + 1);
            let a = at_rim(j);
            let b = at_rim(j + 1);
            face(sand, &[u, v, b, a], Vec3::Y);
            rings[0].push(a.xz());
            rings[1].push(u.xz());
        }
        collide_platform(&mut m, &[&rings[0], &rings[1]], 1.3, 45.);
    }
    // The open side of each excavated bench faces up into the cut. Close its
    // rock body beneath the sump and down its outside edge against the uncut land.
    let underside = m.part([105, 97, 86]);
    let base_y = -depth - 1.;
    for j in 0..n {
        let (u, v) = (at_rim(j), at_rim(j + 1));
        let low = |p: Vec3| Vec3::new(p.x, base_y, p.z);
        face(
            underside,
            &[u, v, low(v), low(u)],
            Vec3::new(u.x + v.x, 0., u.z + v.z),
        );
        face(underside, &[low(u), low(v), Vec3::Y * base_y], Vec3::NEG_Y);
    }
    if p.excavator {
        // A crawler-mounted bucket-wheel excavator at the foot of the working face.
        let y = 1.3 - depth;
        cuboid(&mut m, STEEL, -6., 0., y, y + 5., 34., 24.);
        cuboid(&mut m, METAL, -6., 0., y + 5., y + 17., 26., 13.);
        for z in [-4., 4.] {
            let axle = Vec3::new(63., y + 24., z);
            wire(m.part(STEEL), Vec3::new(-8., y + 13., z), axle, 3.);
            wire(
                m.part(STEEL),
                Vec3::new(-32., y + 27., z),
                Vec3::new(0., y + 40., z),
                1.4,
            );
            wire(m.part(STEEL), Vec3::new(0., y + 40., z), axle, 1.4);
            let n = 20;
            for j in 0..n {
                let point = |i: usize, r: f32| {
                    let t = TAU * i as f32 / n as f32;
                    axle + Vec3::new(r * t.cos(), r * t.sin(), 0.)
                };
                wire(m.part(TRIM), point(j, 12.), point(j + 1, 12.), 1.);
                if j % 2 == 0 {
                    wire(m.part(STEEL), axle, point(j, 13.5), 1.1);
                }
            }
        }
        m.collide(Vec3::new(63., y + 24., 0.), Vec3::new(22., 22., 10.));
    }
    // The excavation proper is collidable terrain; this box covers the flat sump.
    m.collide(
        Vec3::new(0., -depth, 0.),
        Vec3::new(a * 0.16, 2.6, b * 0.16),
    );
    Some(m)
}
