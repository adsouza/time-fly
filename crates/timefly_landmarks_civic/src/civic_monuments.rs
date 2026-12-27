//! National Mall, Arc de Triomphe (Étoile), and Palace of Westminster.

use crate::models::{Lod, Model};
use crate::parts::{battered, face, lathe, prism, prism_colliders, slab, solid, wire};
use crate::prelude::*;
use std::f32::consts::{PI, TAU};
use timefly_core::landmarks::params::modern::Etoile;
use timefly_core::landmarks::params::phases::{Capitol, MallFeature, WashingtonMonument};
use timefly_core::landmarks::params::sites::SiteYear;
use timefly_landmarks_kit::surveyed_parts::{self as domes, Feature, Site};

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

pub fn mall(p: &MallFeature, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    match *p {
        MallFeature::Capitol { phase } => capitol(&mut m, phase, lod),
        MallFeature::Obelisk { phase } => obelisk(&mut m, phase),
        MallFeature::Lincoln {} => super::lincoln::memorial(&mut m, lod),
        MallFeature::Pool {} => {
            cuboid(&mut m, TRIM, 0., 0., -1., 0.7, 623., 54.);
            cuboid(&mut m, [84, 134, 159], 0., 0., 0.7, 1.1, 618., 50.);
        }
        MallFeature::Lawn {} => {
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
    }
    Some(m)
}

/// The Capitol at `phase`: its wings as built, and from the first dome on the centre.
fn capitol(m: &mut Model, phase: Capitol, lod: Lod) {
    let wings = if phase < Capitol::FirstDome {
        vec![42.]
    } else if phase < Capitol::HouseWing {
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
    if phase >= Capitol::FirstDome {
        capitol_centre(m, phase, lod);
    }
}

/// The Capitol's centre: its porticoes and its dome, the first or the cast-iron one.
fn capitol_centre(m: &mut Model, phase: Capitol, lod: Lod) {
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
    let h = if phase >= Capitol::IronDome { 88. } else { 48. };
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
    if phase >= Capitol::IronDome && lod != Lod::Far {
        for j in 0..36 {
            let c = ring_point(16.1, 0., TAU * j as f32 / 36.);
            lathe(m.part(TRIM), c.xz(), &[(0.65, 35.), (0.58, 49.)], 6, 0.);
        }
    }
}

/// The Washington Monument at `phase`: the stump the work stopped at, or the finished shaft and
/// its pyramidion.
fn obelisk(m: &mut Model, phase: WashingtonMonument) {
    let h = if phase < WashingtonMonument::Finished {
        46.
    } else {
        152.
    };
    battered(
        m,
        MARBLE,
        Vec2::ZERO,
        (-1., Vec2::splat(16.8)),
        (
            h,
            Vec2::splat(if phase < WashingtonMonument::Finished {
                15.3
            } else {
                10.5
            }),
        ),
    );
    if phase >= WashingtonMonument::Finished {
        battered(
            m,
            TRIM,
            Vec2::ZERO,
            (h, Vec2::splat(10.5)),
            (169.3, Vec2::splat(0.25)),
        );
    }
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

/// Westminster's four clock faces and steep iron roof cap the surveyed riverside wings.
pub fn westminster(p: &SiteYear, lod: Lod) -> Option<Model> {
    let site = Site::named(&p.site)?;
    let era = site.at(p.year);
    let mut m = domes::surveyed(era, lod)?;
    if era.has(Feature::ClockTower) {
        clock_tower(&mut m, lod);
    }
    if era.has(Feature::VictoriaTower) {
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
    use timefly_core::deep_time::CalendarYear;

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
}
