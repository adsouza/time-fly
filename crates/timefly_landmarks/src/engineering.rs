//! Large open excavations, radio reflectors and civic structures, in metres on the site's axes.
use std::f32::consts::{PI, TAU};
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::params::modern::{Etoile, OpenPit, PitRock, Reflector};
use timefly_core::landmarks::params::sites::{MallFeature, ReclaimedShores, SiteYear};

use crate::prelude::*;

use super::models::{Lod, Model};
use super::parts::{battered, face, lathe, prism, prism_colliders, slab, solid, wire};
use timefly_core::region::ground_feature::pit_level;

const METAL: [u8; 3] = [184, 194, 199];
const STEEL: [u8; 3] = [96, 106, 112];
const MARBLE: [u8; 3] = [225, 218, 197];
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

/// The exposed rock follows the same bench function as the terrain and fly collision.
pub fn open_pit(p: &OpenPit, lod: Lod) -> Option<Model> {
    let [a, b, depth] = p.pit_m;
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

/// The east front opens onto the central chamber; the solid side bays carry
/// the entrances to the two inscription chambers. Lincoln faces the Mall.
fn lincoln_chamber(m: &mut Model) {
    use crate::geometry::{oval, taper};
    let limestone = [187, 177, 155];
    let recess = [118, 109, 95];
    let statue = [244, 240, 228];
    for x in [-15., 15.] {
        cuboid(m, limestone, x, 0., 3.5, 21., 11.8, 23.);
    }
    cuboid(m, recess, 0., -11., 3.5, 21., 19., 1.);
    cuboid(m, limestone, 0., 10.5, 18.5, 21., 19., 2.);
    // Eight Ionic columns flank a 60 ft wide central chamber.
    for side in [-1., 1.] {
        for z in [-8.1, -2.7, 2.7, 8.1] {
            let c = Vec2::new(9.15 * side, z);
            lathe(
                m.part(TRIM),
                c,
                &[(0.87, 4.), (0.72, 19.), (1., 19.4)],
                12,
                0.,
            );
            m.collide(Vec3::new(c.x, 11.5, c.y), Vec3::new(1.5, 15., 1.5));
        }
    }
    // The 19 ft seated figure on its 10 ft pedestal and marble plinth.
    cuboid(m, [189, 167, 147], 0., -4., 4., 7.05, 4.88, 5.18);
    cuboid(m, statue, 0., -4., 7.05, 7.54, 5.2, 5.25);
    cuboid(m, MARBLE, 0., -5.4, 7.54, 11.8, 3.6, 0.9);
    cuboid(m, MARBLE, 0., -4., 8.6, 9.3, 3.7, 3.4);
    for side in [-1., 1.] {
        let x = side * 0.95;
        cuboid(m, MARBLE, side * 2., -4., 7.54, 10.15, 0.7, 3.6);
        let body = m.part(statue);
        taper(
            body,
            Vec3::new(x, 9.6, -4.7),
            Vec3::new(x, 9.4, -2.3),
            0.85,
            0.65,
        );
        taper(
            body,
            Vec3::new(x, 9.4, -2.3),
            Vec3::new(x, 7.8, -1.95),
            0.65,
            0.48,
        );
        oval(body, Vec3::new(x, 7.87, -1.65), Vec3::new(0.52, 0.30, 0.75));
        taper(
            body,
            Vec3::new(side * 1.25, 11.65, -4.6),
            Vec3::new(side * 1.95, 10.45, -4.1),
            0.51,
            0.42,
        );
        taper(
            body,
            Vec3::new(side * 1.95, 10.45, -4.1),
            Vec3::new(side * 1.95, 10.35, -2.75),
            0.42,
            0.34,
        );
    }
    let body = m.part(statue);
    oval(
        body,
        Vec3::new(0., 10.85, -4.67),
        Vec3::new(1.55, 1.65, 0.88),
    );
    oval(
        body,
        Vec3::new(0., 12.78, -4.4),
        Vec3::new(0.45, 0.57, 0.45),
    );
    m.collide(Vec3::new(0., 10.4, -4.1), Vec3::new(4.5, 5.8, 4.2));
}

pub fn mall(p: &MallFeature, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let year = p.year;
    match p.feature.as_str() {
        "capitol" => capitol(&mut m, year, lod),
        "obelisk" => obelisk(&mut m, year),
        "lincoln" => lincoln(&mut m, lod),
        "pool" => {
            cuboid(&mut m, TRIM, 0., 0., -1., 0.7, 623., 54.);
            cuboid(&mut m, [84, 134, 159], 0., 0., 0.7, 1.1, 618., 50.);
        }
        "lawn" => {
            cuboid(&mut m, [171, 161, 137], 0., 0., -1., 0.56, 1300., 108.);
            for i in -2..=2 {
                cuboid(
                    &mut m,
                    [102, 133, 69],
                    i as f32 * 260.,
                    0.,
                    0.56,
                    0.8,
                    249.,
                    92.,
                );
            }
        }
        _ => return None,
    }
    Some(m)
}

/// The Capitol in `year`: its wings as built, and from 1826 the centre and its dome (the cast
/// iron dome from 1863).
fn capitol(m: &mut Model, year: CalendarYear, lod: Lod) {
    let wings = if year < 1826 {
        vec![42.]
    } else if year < 1857 {
        vec![-42., 42.]
    } else {
        vec![-87., -43., 43., 87.]
    };
    for x in wings {
        cuboid(m, MARBLE, x, 0., -1., 19., 48., 65.);
        cuboid(m, TRIM, x, 0., 19., 21., 50., 68.);
        if lod != Lod::Far {
            for k in -3..=3 {
                for z in [-32.7, 32.7] {
                    cuboid(m, STEEL, x + k as f32 * 5.8, z, 6., 13., 2.1, 1.);
                }
            }
        }
    }
    if year >= 1826 {
        capitol_centre(m, year, lod);
    }
}

/// The Capitol's centre: its porticoes and its dome, the first or (from 1863) the iron one.
fn capitol_centre(m: &mut Model, year: CalendarYear, lod: Lod) {
    cuboid(m, MARBLE, 0., 0., -1., 23., 48., 73.);
    for z in [-39., 39.] {
        for i in 0..8 {
            let x = -19. + i as f32 * 5.4;
            lathe(
                m.part(MARBLE),
                Vec2::new(x, z),
                &[(1.3, 1.), (1., 21.)],
                10,
                0.,
            );
        }
        cuboid(m, TRIM, 0., z, 20.5, 23.5, 44., 11.);
    }
    let h = if year >= 1863 { 88. } else { 48. };
    let n = resolution(lod, 48, 32, 16);
    let profile = [
        (17., 22.),
        (17., h * 0.51),
        (15.8, h * 0.52),
        (15.4, h * 0.60),
        (17., h * 0.62),
        (14.8, h * 0.69),
        (12., h * 0.76),
        (8., h * 0.82),
        (4., h * 0.86),
        (3.8, h * 0.91),
        (2., h * 0.93),
        (1.3, h * 0.99),
        (0., h),
    ];
    lathe(m.part(MARBLE), Vec2::ZERO, &profile, n, 0.);
    m.collide(
        Vec3::new(0., (h + 22.) * 0.5, 0.),
        Vec3::new(18., h - 22., 18.),
    );
    if year >= 1863 && lod != Lod::Far {
        for j in 0..36 {
            let c = ring_point(16.1, 0., TAU * j as f32 / 36.);
            lathe(m.part(TRIM), c.xz(), &[(0.65, 35.), (0.58, 49.)], 6, 0.);
        }
    }
}

/// The Washington Monument in `year`: the stump left in 1854, or the finished shaft and its
/// pyramidion (1884).
fn obelisk(m: &mut Model, year: CalendarYear) {
    let h = if year < 1884 { 46. } else { 152. };
    battered(
        m,
        MARBLE,
        Vec2::ZERO,
        (-1., Vec2::splat(16.8)),
        (h, Vec2::splat(if year < 1884 { 15.3 } else { 10.5 })),
    );
    if year >= 1884 {
        battered(
            m,
            TRIM,
            Vec2::ZERO,
            (h, Vec2::splat(10.5)),
            (169.3, Vec2::splat(0.25)),
        );
    }
}

/// The Lincoln Memorial: its stepped base, the chamber, the colonnade round it and the attic.
fn lincoln(m: &mut Model, lod: Lod) {
    for i in 0..4 {
        let k = i as f32;
        cuboid(m, TRIM, 0., 0., k - 1., k + 1., 58. - 2. * k, 38. - 2. * k);
    }
    lincoln_chamber(m);
    for i in 0..12 {
        for j in 0..8 {
            if i != 0 && i != 11 && j != 0 && j != 7 {
                continue;
            }
            let c = Vec2::new(-24.2 + 4.4 * i as f32, -13.9 + 3.97 * j as f32);
            lathe(
                m.part(MARBLE),
                c,
                &[(1.22, 4.), (0.94, 19.5), (1.36, 20.3)],
                resolution(lod, 20, 12, 8),
                0.,
            );
            m.collide(Vec3::new(c.x, 12., c.y), Vec3::new(2., 16., 2.));
        }
    }
    cuboid(m, TRIM, 0., 0., 20., 24., 52., 31.);
    cuboid(m, MARBLE, 0., 0., 24., 27., 47., 26.);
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

pub fn etoile(p: &Etoile, lod: Lod) -> Option<Model> {
    let avenues = p.avenues;
    let mut m = Model::default();
    // Site x along the monument's width. The Champs-Élysées runs through the taller arch.
    if avenues {
        for j in 0..12 {
            let mut street = Model::default();
            cuboid(&mut street, [119, 116, 111], 0., 62., -1., 0.58, 12., 92.);
            m.extend_turned(street, Vec2::ZERO, j as f32 * PI / 6.);
        }
    }
    lathe(
        m.part(TRIM),
        Vec2::ZERO,
        &[(40., 0.), (40., 0.7), (38.5, 0.7)],
        resolution(lod, 48, 32, 20),
        0.,
    );
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            cuboid(&mut m, MARBLE, 14.9 * sx, 6.8 * sz, 0., 30., 14.5, 8.1);
            if lod != Lod::Far {
                cuboid(&mut m, TRIM, 15. * sx, 10.9 * sz, 2., 3.5, 9., 2.);
                for k in 0..3 {
                    let c = Vec2::new((12.5 + k as f32 * 2.4) * sx, 10.8 * sz);
                    lathe(
                        m.part(TRIM),
                        c,
                        &[
                            (1., 3.5),
                            (1.4, 6.),
                            (0.9, 9. + (1. - (k as f32 - 1.).abs()) * 2.),
                            (0.35, 11.),
                        ],
                        8,
                        0.,
                    );
                }
            }
        }
    }
    // Voussoirs over both openings, divided into convex strips so the fly can pass under either.
    for side in [false, true] {
        let (radius, spring, thick) = if side {
            (2.8, 15., 14.5)
        } else {
            (7.7, 22., 8.1)
        };
        for k in 0..12 {
            let arc = |i: usize| {
                let t = PI * i as f32 / 12.;
                Vec2::new(radius * t.cos(), spring + radius * t.sin())
            };
            let a = arc(k);
            let b = arc(k + 1);
            for sign in [-1., 1.] {
                let mut band = Model::default();
                let offset = if side { 14.9 } else { 6.8 };
                let centre = sign * offset;
                let cap = 30.3;
                slab(
                    band.part(MARBLE),
                    centre - thick / 2.,
                    centre + thick / 2.,
                    &[a, b, Vec2::new(b.x, cap), Vec2::new(a.x, cap)],
                );
                let lo = a.y.max(b.y);
                band.collide(
                    Vec3::new(centre, (lo + cap) / 2., (a.x + b.x) / 2.),
                    Vec3::new(thick, cap - lo, (a.x - b.x).abs()),
                );
                m.extend_turned(band, Vec2::ZERO, if side { 0. } else { PI / 2. });
            }
        }
    }
    cuboid(&mut m, MARBLE, 0., 0., 30., 42., 44.5, 21.8);
    cuboid(&mut m, TRIM, 0., 0., 40., 42., 45.5, 22.6);
    cuboid(&mut m, MARBLE, 0., 0., 42., 48.5, 43., 20.5);
    cuboid(&mut m, TRIM, 0., 0., 48.5, 49.5, 44.5, 22.);
    if p.tomb {
        cuboid(&mut m, [93, 87, 78], 0., 0., 0.7, 1.1, 3., 2.);
    }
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

/// Closed, surveyed islands. Only scanline intervals within the actual shore carry collision,
/// preserving channels and open water inside the archipelago's rectangular reservation.
pub fn shores(p: &ReclaimedShores, _lod: Lod) -> Option<Model> {
    let site = p.site.as_str();
    let data = match site {
        "the-world" => include_str!("../../../data/landmarks/sites/the-world.json"),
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

/// Westminster's four clock faces and steep iron roof cap the surveyed riverside wings.
pub fn westminster(p: &SiteYear, lod: Lod) -> Option<Model> {
    let mut m = super::domes::surveyed_parts(p, lod)?;
    if p.year >= 1859 {
        clock_tower(&mut m, lod);
    }
    if p.year >= 1860 {
        victoria_tower(&mut m, lod);
    }
    Some(m)
}

/// The square Victoria Tower over the surveyed Sovereign's Entrance: three tall windows a
/// side in two stages, and an octagonal turret at each corner.
fn victoria_tower(m: &mut Model, lod: Lod) {
    let stone = [188, 168, 130];
    let corners = [
        [-111.5, -59.9],
        [-131.5, -62.4],
        [-134.0, -42.7],
        [-113.9, -40.2],
    ];
    let ring = corners.map(Vec2::from);
    let centre = ring.iter().sum::<Vec2>() / 4.;
    prism(m.part(stone), &ring, 14., 84., true);
    prism_colliders(m, &ring, 14., 84.);
    for i in 0..4 {
        let [a, b] = [ring[i], ring[(i + 1) % 4]];
        let along = (b - a).normalize();
        let out = (a + b) * 0.5 - centre;
        let normal = Vec3::new(out.x, 0., out.y).normalize();
        super::castles::round(
            m,
            stone,
            a,
            &[(2.3, 0.), (2.3, 88.), (2.7, 89.), (2.3, 90.), (0.2, 98.5)],
            8,
        );
        m.collide(Vec3::new(a.x, 47., a.y), Vec3::new(4.2, 94., 4.2));
        if lod == Lod::Far {
            continue;
        }
        for (low, high) in [(24., 44.), (50., 78.)] {
            for k in [-1., 0., 1.] {
                let foot = a.lerp(b, 0.5) + along * (k * 4.6);
                let at = |side: f32, y: f32| {
                    let p = foot + along * side;
                    Vec3::new(p.x, y, p.y) + normal * 0.08
                };
                let window = [
                    at(-1.3, low),
                    at(1.3, low),
                    at(1.3, high - 3.),
                    at(0., high),
                    at(-1.3, high - 3.),
                ];
                face(m.part(STEEL), &window, normal);
            }
        }
    }
}

/// The Elizabeth Tower and Big Ben's four dials.
fn clock_tower(m: &mut Model, lod: Lod) {
    let (x, z) = (141.3, 3.2);
    let stone = [188, 168, 130];
    cuboid(m, stone, x, z, -1., 61., 12.2, 12.2);
    cuboid(m, TRIM, x, z, 59., 62., 13.1, 13.1);
    battered(
        m,
        STEEL,
        Vec2::new(x, z),
        (62., Vec2::splat(13.)),
        (76., Vec2::splat(8.)),
    );
    cuboid(m, TRIM, x, z, 76., 81., 8., 8.);
    battered(
        m,
        STEEL,
        Vec2::new(x, z),
        (81., Vec2::splat(9.)),
        (94., Vec2::splat(1.)),
    );
    cuboid(m, [182, 148, 80], x, z, 94., 96., 0.7, 0.7);
    for side in 0..4 {
        let angle = side as f32 * PI / 2.;
        let normal = Vec3::new(angle.cos(), 0., angle.sin());
        let right = Vec3::Y.cross(normal);
        let center = Vec3::new(x, 54., z) + normal * 6.18;
        let n = resolution(lod, 32, 20, 12);
        let dial: Vec<_> = (0..n)
            .map(|j| {
                let a = TAU * j as f32 / n as f32;
                center + (right * a.cos() + Vec3::Y * a.sin()) * 3.5
            })
            .collect();
        face(m.part([238, 231, 208]), &dial, normal);
        let hand = center + normal * 0.09;
        wire(m.part(STEEL), hand, hand + Vec3::Y * 2.8, 0.17);
        wire(m.part(STEEL), hand, hand + right * 1.6 + Vec3::Y * 0.7, 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::build;
    use timefly_core::landmarks::table::shipped;

    /// The Victoria Tower stands from the ground to its turrets, and only from 1860.
    #[test]
    fn westminster_has_its_victoria_tower() {
        let site = |year| SiteYear {
            site: "westminster".into(),
            year: CalendarYear::from_chronology(year).expect("a year"),
        };
        let covers = |year, y: f32| {
            let m = westminster(&site(year), Lod::Mid).expect("westminster");
            m.colliders.iter().any(|c| {
                let d = (c.centre - Vec3::new(-122.7, y, -51.3)).abs();
                d.cmple(c.half).all()
            })
        };
        for y in [20., 50., 80.] {
            assert!(covers(1860, y), "nothing at {y} m");
        }
        assert!(!covers(1852, 50.));
    }

    pub(super) fn check_stages(ranks: &[u32]) {
        for rank in ranks {
            let sites: Vec<_> = shipped()
                .entries
                .iter()
                .filter(|e| e.rank == *rank)
                .collect();
            assert!(!sites.is_empty(), "missing rank {rank}");
            for e in sites {
                for s in e.stages.iter().filter(|stage| stage.state.has_footprint()) {
                    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                        let model = build(&s.params, &crate::Seat::default(), lod).expect(&e.id);
                        assert!(!model.colliders.is_empty(), "{} {}", e.id, s.from);
                        let mut triangles = 0;
                        for tri in model.triangles() {
                            for v in tri {
                                assert!(
                                    v.is_finite()
                                        && v.x.abs() as f64 <= e.footprint.rect[0] / 2. + 0.05
                                        && v.z.abs() as f64 <= e.footprint.rect[1] / 2. + 0.05,
                                    "{} {} {lod:?}: {v}",
                                    e.id,
                                    s.from
                                );
                            }
                            triangles += 1;
                        }
                        assert!(triangles > 0);
                    }
                }
            }
        }
    }

    #[test]
    fn task_40_stages_fit_all_lods() {
        check_stages(&[109, 110, 111, 112, 113, 114, 115]);
    }

    #[test]
    fn task_41_stages_fit_all_lods() {
        check_stages(&[116, 117, 118, 119, 120, 121, 122, 123]);
    }

    #[test]
    fn task_37_stages_fit_all_lods() {
        check_stages(&[88, 89, 90, 91, 92, 93, 94]);
    }

    #[test]
    fn task_36_stages_fit_all_lods() {
        check_stages(&[85, 86, 87, 95]);
    }

    #[test]
    fn task_35_stages_fit_all_lods() {
        check_stages(&[79, 80, 81, 82, 83]);
    }

    #[test]
    fn platform_falls_and_both_arch_openings_stay_clear() {
        let check = |id: &str, year: i32, v: Vec3| {
            let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
            let s = entry.stages.iter().rev().find(|s| s.from <= year).unwrap();
            let m = build(&s.params, &crate::Seat::default(), Lod::Full).unwrap();
            m.colliders
                .iter()
                .any(|c| ((v - c.centre).abs() - c.half).max_element() <= 0.)
        };
        assert!(check("arecibo", 1991, Vec3::new(0., 137., 0.)));
        assert!(!check("arecibo", 2026, Vec3::new(0., 137., 0.)));
        // Surveyed support centers in each reflector's frame. Arecibo's towers
        // remain after the platform falls; the idealized support ring is empty.
        for year in [1991, 2026] {
            assert!(check("arecibo", year, Vec3::new(214.93, 90., 9.91)));
            assert!(!check("arecibo", year, ring_point(152.5 * 1.07, 90., 0.27)));
        }
        assert!(check("fast", 2026, Vec3::new(208.80, 90., 227.62)));
        assert!(!check("fast", 2026, ring_point(250. * 1.07, 90., 0.27)));
        assert!(!check("lincoln-memorial", 2026, Vec3::new(0., 12., 8.)));
        assert!(check("lincoln-memorial", 2026, Vec3::new(0., 12., -4.)));
        for p in [Vec3::new(18., 10., 0.), Vec3::new(0., 10., 8.)] {
            assert!(!check("arc-de-triomphe", 2026, p));
        }
        assert!(check("arc-de-triomphe", 2026, Vec3::new(15., 10., 8.)));
    }
}
