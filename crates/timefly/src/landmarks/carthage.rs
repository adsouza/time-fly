//! Schematic reconstructions on the Byrsa slope and at the seafront baths.
//! The surrounding city blocks come from the dated population records.
use super::models::{Lod, Model};
use super::parts::{block, lathe, slab};
use bevy::prelude::*;
use timefly_core::landmarks::params::sites::SitePhase;

const STONE: [u8; 3] = [185, 150, 108];
const LIME: [u8; 3] = [223, 204, 165];
const CLAY: [u8; 3] = [175, 87, 56];
const SHADE: [u8; 3] = [78, 53, 42];

fn wall(m: &mut Model, colour: [u8; 3], x: f32, z: f32, w: f32, d: f32, h: f32) {
    let centre = Vec3::new(x, (h - 0.4) * 0.5, z);
    let size = Vec3::new(w, h + 0.4, d);
    block(m.part(colour), centre - size * 0.5, centre + size * 0.5);
    m.collide(centre, size);
}

// Earlier hillside workshops. Low sheds open onto walled yards with clay hearths.
fn workshops(m: &mut Model, lod: Lod) {
    for side in [-1., 1.] {
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 20.;
            let z = side * 13.;
            let h = [4.2, 3.4, 4.8, 3.9][i];
            wall(m, STONE, x, z + side * 5., 17., 7., h);
            wall(m, LIME, x - 7., z - side * 3., 3., 9., 2.8);
            wall(m, STONE, x + 8., z - side * 3., 0.7, 9., 1.4);
            if lod == Lod::Far {
                continue;
            }
            let at = Vec2::new(x + 3., z - side * 3.);
            lathe(
                m.part(CLAY),
                at,
                &[(0., -0.4), (1.5, -0.4), (1.2, 1.4), (0.7, 2.1), (0., 2.1)],
                10,
                0.,
            );
            m.collide(Vec3::new(at.x, 1., at.y), Vec3::new(3., 2.2, 3.));
            if lod == Lod::Full {
                wall(m, SHADE, x - 1., z + side * 1.5, 2.3, 0.2, 2.6);
                wall(m, STONE, x - 3., z - side * 4., 2.5, 1.5, 1.);
                lathe(
                    m.part(SHADE),
                    at,
                    &[(0., 2.1), (0.48, 2.1), (0.43, 2.18), (0., 2.18)],
                    10,
                    0.,
                );
            }
        }
    }
}

fn byrsa(m: &mut Model, lod: Lod, occupied: bool) {
    // Two rows of courts facing a shop street, split by a cross lane.
    for side in [-1., 1.] {
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 10. + if i < 4 { -2. } else { 2. };
            let z = side * 13.;
            let h = [6.4, 3.8, 7.3, 5.6][i % 4];
            if !occupied {
                // Only the masonry footings remain. Leave the entrances open.
                wall(m, STONE, x, z + side * 9., 9.8, 0.7, 1.2);
                wall(m, STONE, x - 4.6, z, 0.6, 18., h * 0.23);
                wall(m, STONE, x + 1.5, z - side * 8.7, 6.8, 0.6, 0.85);
                if lod != Lod::Far {
                    wall(m, STONE, x, z + side * 3., 9., 0.55, 0.65);
                    wall(m, STONE, x + 1., z + side * 6., 0.55, 5.5, 1.1);
                }
                continue;
            }
            let finish = if i % 3 == 0 { STONE } else { LIME };
            wall(m, finish, x, z + side * 6.5, 9.8, 5.5, h);
            wall(m, finish, x - 3.4, z, 3., 7.5, h * 0.85);
            wall(m, finish, x + 3.4, z, 3., 7.5, h * 0.78);
            wall(m, STONE, x + 1.3, z - side * 6.5, 7.2, 5.5, 3.5);
            if lod == Lod::Full {
                // Shop openings, fabric shades and low roof parapets.
                let front = z - side * 9.3;
                block(
                    m.part(SHADE),
                    Vec3::new(x - 1., 0., front - 0.08),
                    Vec3::new(x + 1., 2.65, front + 0.08),
                );
                let awning = Vec3::new(x + 0.8, 2.9, front - side * 0.85);
                let size = Vec3::new(5.2, 0.16, 1.8);
                block(
                    m.part(if i % 2 == 0 { CLAY } else { [58, 114, 118] }),
                    awning - size * 0.5,
                    awning + size * 0.5,
                );
                m.collide(awning, size);
                for dz in [4., 9.] {
                    let p = Vec3::new(x, h + 0.18, z + side * dz);
                    let size = Vec3::new(9.8, 0.36, 0.3);
                    block(m.part(finish), p - size * 0.5, p + size * 0.5);
                    m.collide(p, size);
                }
            }
        }
    }
}

fn baths(m: &mut Model, lod: Lod, phase: &str) {
    // Matching bathing suites flank a central vaulted hall. Its roof fell
    // before the hot room's, while parts of the baths were still used.
    let intact = phase == "intact";
    let open = intact || phase == "partial";
    for side in [-1., 1.] {
        for (i, z) in [-29., 0., 29.].into_iter().enumerate() {
            let x = side * 55.;
            if open {
                let h = [9., 13., 10.][i];
                wall(m, LIME, x, z, 42., 23., h);
                let poly = [
                    Vec2::new(z - 12., h),
                    Vec2::new(z, h + 4.),
                    Vec2::new(z + 12., h),
                ];
                slab(m.part(CLAY), x - 22., x + 22., &poly);
                m.collide(Vec3::new(x, h + 2., z), Vec3::new(44., 4., 24.));
            } else {
                for dz in [-11., 11.] {
                    wall(m, STONE, x, z + dz, 42., 1.8, 2. + i as f32);
                }
                for dx in [-20., -6., 8., 20.] {
                    wall(
                        m,
                        STONE,
                        x + dx,
                        z,
                        1.6,
                        20.,
                        if phase == "late" { 6. } else { 2.5 },
                    );
                }
            }
        }
        if lod != Lod::Far {
            for i in -6..=6 {
                let x = side * 81.;
                let z = i as f32 * 6.;
                let h = if open { 7. } else { 1. + (i + 6) as f32 % 3. };
                lathe(
                    m.part(LIME),
                    Vec2::new(x, z),
                    &[(0., -0.4), (0.95, -0.4), (0.72, h), (0., h)],
                    8,
                    0.,
                );
                m.collide(Vec3::new(x, h / 2., z), Vec3::new(1.8, h, 1.8));
            }
            if open {
                wall(m, LIME, side * 85., 0., 2., 78., 7.5);
            }
        }
    }
    for (z, standing) in [(-15., intact), (18., open)] {
        if standing {
            wall(m, LIME, 0., z, 54., 28., 18.);
            let roof: Vec<_> = (0..=12)
                .map(|i| {
                    let t = std::f32::consts::PI * i as f32 / 12.;
                    Vec2::new(z + 14. * t.cos(), 18. + 9. * t.sin())
                })
                .collect();
            slab(m.part(CLAY), -27., 27., &roof);
            m.collide(Vec3::new(0., 22.5, z), Vec3::new(54., 9., 28.));
        } else {
            for x in [-25., -9., 9., 25.] {
                wall(
                    m,
                    STONE,
                    x,
                    z,
                    2.5,
                    27.,
                    if phase == "partial" { 9. } else { 4.5 },
                );
            }
        }
    }
}

pub(super) fn build(st: &SitePhase, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let phase = st.phase.as_str();
    match (st.site.as_str(), phase) {
        ("carthage-byrsa", "workshops") => workshops(&mut m, lod),
        ("carthage-byrsa", "intact" | "ruins") => byrsa(&mut m, lod, phase == "intact"),
        ("carthage-baths", "intact" | "partial" | "late" | "ruins") => baths(&mut m, lod, phase),
        _ => return None,
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        landmarks::{standing_at, table::shipped},
    };

    #[test]
    fn carthage_has_occupied_buried_and_excavated_phases() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let height = |id: &str, year| {
                let entry = shipped().entries.iter().find(|e| e.id == id).unwrap();
                let Some(s) = standing_at(entry, YearsBp::of_year(year)) else {
                    return 0.;
                };
                let m = crate::landmarks::models::build(
                    &s.params,
                    &crate::landmarks::Seat::default(),
                    lod,
                )
                .unwrap();
                assert!(!m.colliders.is_empty());
                m.triangles().flatten().map(|p| p.y).fold(0., f32::max)
            };
            let byrsa = |year| height("carthage-byrsa", year);
            // The last Punic slider stop predates the houses on the slope.
            let stops = timefly_core::deep_time::StopCatalog::shipped();
            let punic = stops.next(YearsBp::of_year(-145));
            assert_eq!(punic, YearsBp::of_year(-229));
            assert!((4.0..5.0).contains(&byrsa(-229)));
            assert!(byrsa(-146) > 7.);
            assert!((0.5..2.).contains(&byrsa(-145)));
            assert_eq!(byrsa(200), 0.);
            assert!((0.5..2.).contains(&byrsa(2026)));
            let baths = |year| height("carthage-baths", year);
            assert_eq!(baths(161), 0.);
            assert!(baths(200) > 20. && baths(400) > 20.);
            assert!(baths(500) < 7. && baths(2026) < 5.);
        }
    }
}
