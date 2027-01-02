use super::*;
use crate::doors::MAX_LAMPS;
use crate::giza::pyramid;
use crate::interiors::probe::blocked;
use crate::mine::probe::whole;
use crate::models::{Finish, Lod};
use timefly_core::flight::underground::Cavity;

fn khufu_params(interior: KhufuInterior) -> Pyramid {
    let (height_m, casing) = if interior == KhufuInterior::Modern {
        (138.5, Casing::Stripped)
    } else {
        (146.6, Casing::Smooth)
    };
    Pyramid {
        base_m: 230.3,
        height_m,
        casing,
        gash: None,
        steps: None,
        interior: Some(interior),
    }
}

fn build_era(interior: KhufuInterior, lod: Lod) -> Model {
    pyramid(&khufu_params(interior), lod).expect("khufu model")
}

fn main_tour(interior: KhufuInterior) -> Vec<Vec3> {
    let x_out = if interior == KhufuInterior::Modern {
        104.0
    } else {
        106.0
    };
    vec![
        Vec3::new(x_out, 18.2, Z_MAIN),
        Vec3::new(92.0, 18.2, Z_MAIN),
        Vec3::new(72.5, 8.45, Z_MAIN),
        Vec3::new(68.0, 8.45, Z_MAIN),
        Vec3::new(40.0, 22.45, Z_MAIN),
        Vec3::new(38.0, 22.45, Z_MAIN),
        Vec3::new(5.5, 22.45, Z_MAIN),
        Vec3::new(3.5, 22.2, Z_MAIN),
        Vec3::new(0.0, 22.5, 5.4),
        Vec3::new(3.5, 22.2, Z_MAIN),
        Vec3::new(5.5, 22.45, Z_MAIN),
        Vec3::new(38.0, 22.45, Z_MAIN),
        Vec3::new(38.0, 25.4, Z_MAIN),
        Vec3::new(36.0, 25.4, Z_MAIN),
        Vec3::new(-2.0, 44.4, Z_MAIN),
        Vec3::new(-3.2, 44.4, Z_MAIN),
        Vec3::new(-8.2, 44.4, Z_MAIN),
        Vec3::new(-15.1, 44.6, Z_MAIN),
        Vec3::new(-15.1, 44.6, 3.0),
    ]
}

fn mamun_tour(interior: KhufuInterior) -> Vec<Vec3> {
    let x_out = if interior == KhufuInterior::Modern {
        111.0
    } else {
        113.0
    };
    vec![
        Vec3::new(x_out, 8.45, 0.0),
        Vec3::new(70.2, 8.45, 0.0),
        Vec3::new(70.2, 8.45, Z_MAIN),
        Vec3::new(68.0, 8.45, Z_MAIN),
        Vec3::new(40.0, 22.45, Z_MAIN),
    ]
}

fn sub_tour() -> Vec<Vec3> {
    vec![
        Vec3::new(70.2, 8.45, Z_MAIN),
        Vec3::new(70.2, 4.8, Z_MAIN),
        Vec3::new(68.0, 4.8, Z_MAIN),
        Vec3::new(39.5, -9.45, Z_MAIN),
        Vec3::new(38.0, -9.45, Z_MAIN),
        Vec3::new(36.5, -9.45, Z_MAIN),
        Vec3::new(7.0, -24.2, Z_MAIN),
        Vec3::new(4.2, -24.2, Z_MAIN),
        Vec3::new(0.0, -23.6, 5.0),
        Vec3::new(-4.0, -24.2, 4.0),
        Vec3::new(-16.5, -24.2, 4.0),
    ]
}

fn well_tour() -> Vec<Vec3> {
    vec![
        Vec3::new(38.0, -9.45, Z_MAIN),
        Vec3::new(38.0, -9.45, 2.0),
        Vec3::new(38.0, 4.0, 2.0),
        Vec3::new(38.0, 4.0, 0.0),
        Vec3::new(38.0, 4.0, 2.0),
        Vec3::new(38.0, 22.45, 2.0),
        Vec3::new(38.0, 22.45, Z_MAIN),
    ]
}

fn queen_breach_tour() -> Vec<Vec3> {
    vec![Vec3::new(0.0, 22.0, 6.0), Vec3::new(0.0, 21.8, 13.5)]
}

fn relieving_tour() -> Vec<Vec3> {
    vec![
        Vec3::new(-3.2, 44.4, Z_MAIN),
        Vec3::new(-3.2, 50.8, Z_MAIN),
        Vec3::new(-13.4, 50.8, Z_MAIN),
        Vec3::new(-15.1, 50.8, 3.0),
        Vec3::new(-13.4, 50.8, Z_MAIN),
        Vec3::new(-13.4, 54.4, Z_MAIN),
        Vec3::new(-15.1, 54.4, 3.0),
        Vec3::new(-13.4, 54.4, Z_MAIN),
        Vec3::new(-13.4, 57.8, Z_MAIN),
        Vec3::new(-15.1, 57.8, 3.0),
        Vec3::new(-13.4, 57.8, Z_MAIN),
        Vec3::new(-13.4, 61.2, Z_MAIN),
        Vec3::new(-15.1, 61.2, 3.0),
        Vec3::new(-13.4, 61.2, Z_MAIN),
        Vec3::new(-13.4, 64.5, Z_MAIN),
        Vec3::new(-15.1, 64.5, 3.0),
    ]
}

fn nfc_tour() -> Vec<Vec3> {
    vec![
        Vec3::new(93.0, 18.2, Z_MAIN),
        Vec3::new(93.0, 21.5, Z_MAIN),
        Vec3::new(87.0, 21.5, Z_MAIN),
    ]
}

#[test]
fn all_three_eras_fly_through_chambers_without_obstruction() {
    for era in [
        KhufuInterior::Ancient,
        KhufuInterior::Forced,
        KhufuInterior::Modern,
    ] {
        let m = build_era(era, Lod::Full);
        assert!(m.tomb, "{era:?}");
        assert!(m.dusk.is_some(), "{era:?}");
        assert!(m.lamps.len() <= MAX_LAMPS, "{era:?}: {}", m.lamps.len());
        assert!(
            m.colliders.len() < 400,
            "{era:?}: {} colliders",
            m.colliders.len()
        );
        let rooms = Cavity(m.rooms.clone());
        for leg in main_tour(era).windows(2) {
            assert_eq!(
                blocked(&m, leg[0], leg[1]),
                None,
                "{era:?} main leg {leg:?}"
            );
            for i in 1..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.0);
                // Outside the doorway porch is open air.
                if p.x > 101.8 || (era == KhufuInterior::Modern && p.x > 100.2) {
                    continue;
                }
                assert!(rooms.contains(p.as_dvec3()), "{era:?}: {p} outside rooms");
            }
        }
        if has_mamun(era) {
            for leg in mamun_tour(era).windows(2) {
                assert_eq!(
                    blocked(&m, leg[0], leg[1]),
                    None,
                    "{era:?} mamun leg {leg:?}"
                );
                for i in 1..=100 {
                    let p = leg[0].lerp(leg[1], i as f32 / 100.0);
                    if p.x > 109.4 || (era == KhufuInterior::Modern && p.x > 107.8) {
                        continue;
                    }
                    assert!(rooms.contains(p.as_dvec3()), "{era:?}: {p} outside rooms");
                }
            }
            for leg in queen_breach_tour().windows(2) {
                assert_eq!(
                    blocked(&m, leg[0], leg[1]),
                    None,
                    "{era:?} queen_breach leg {leg:?}"
                );
                for i in 0..=100 {
                    let p = leg[0].lerp(leg[1], i as f32 / 100.0);
                    assert!(
                        rooms.contains(p.as_dvec3()),
                        "{era:?} queen_breach: {p} outside rooms"
                    );
                }
            }
        }
        let mut extra_routes = vec![("sub", sub_tour()), ("well", well_tour())];
        if era == KhufuInterior::Modern {
            extra_routes.push(("relieving", relieving_tour()));
            extra_routes.push(("nfc", nfc_tour()));
        }
        for (name, route) in extra_routes {
            for leg in route.windows(2) {
                assert_eq!(
                    blocked(&m, leg[0], leg[1]),
                    None,
                    "{era:?} {name} leg {leg:?}"
                );
                for i in 0..=100 {
                    let p = leg[0].lerp(leg[1], i as f32 / 100.0);
                    assert!(
                        rooms.contains(p.as_dvec3()),
                        "{era:?} {name}: {p} outside rooms"
                    );
                }
            }
        }
        // Compacted side walls of all sloped passages still block sideways escape.
        for (label, x, y) in [
            ("desc_mid", 54.0, -2.2),
            ("desc_deep", 22.0, -16.7),
            ("ascending", 54.0, 15.5),
            ("grand_gallery", 17.0, 35.0),
        ] {
            let inside = Vec3::new(x, y, Z_MAIN);
            for dz in [-3.0_f32, 3.0] {
                let outside = Vec3::new(x, y, Z_MAIN + dz);
                assert!(
                    blocked(&m, inside, outside).is_some(),
                    "{era:?} {label} wall open toward dz={dz}"
                );
            }
        }
    }
}

#[test]
fn interior_surfaces_are_closed_and_front_facing() {
    for era in [
        KhufuInterior::Ancient,
        KhufuInterior::Forced,
        KhufuInterior::Modern,
    ] {
        let m = build_era(era, Lod::Full);
        let mut interior_pts: Vec<Vec3> = main_tour(era).into_iter().skip(2).collect();
        interior_pts.extend([
            Vec3::new(82.0, 13.0, Z_MAIN),
            Vec3::new(54.0, 15.5, Z_MAIN),
            Vec3::new(17.0, 34.8, Z_MAIN),
            Vec3::new(70.2, 4.8, Z_MAIN),
            Vec3::new(58.0, -0.2, Z_MAIN),
            Vec3::new(48.0, -5.2, Z_MAIN),
            Vec3::new(38.0, -9.45, Z_MAIN),
            Vec3::new(22.0, -16.7, Z_MAIN),
            Vec3::new(0.0, -23.6, 5.0),
            Vec3::new(-11.0, -24.2, 4.0),
            Vec3::new(38.0, -4.0, 2.0),
            Vec3::new(38.0, 4.0, 1.5),
            Vec3::new(38.0, 14.0, 2.0),
        ]);
        whole(&m, &interior_pts);
        if has_mamun(era) {
            whole(
                &m,
                &[
                    Vec3::new(70.2, 8.45, 3.0),
                    Vec3::new(70.2, 8.45, Z_MAIN),
                    Vec3::new(0.0, 21.8, 12.0),
                ],
            );
        }
        if era == KhufuInterior::Modern {
            whole(
                &m,
                &[
                    Vec3::new(-8.0, 50.8, Z_MAIN),
                    Vec3::new(-15.1, 50.8, 3.0),
                    Vec3::new(-15.1, 54.4, 3.0),
                    Vec3::new(-15.1, 57.8, 3.0),
                    Vec3::new(-15.1, 61.2, 3.0),
                    Vec3::new(-15.1, 64.5, 3.0),
                    Vec3::new(-13.4, 57.8, Z_MAIN),
                    Vec3::new(90.0, 21.5, Z_MAIN),
                ],
            );
        }
    }
}

#[test]
fn exterior_keeps_sunlit_finish_and_interior_uses_matte() {
    for (era, ext) in [
        (KhufuInterior::Ancient, Finish::Plaster),
        (KhufuInterior::Forced, Finish::Plaster),
        (KhufuInterior::Modern, Finish::Stone),
    ] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = build_era(era, lod);
            if lod == Lod::Full {
                let looks = m.looks();
                assert!(looks.iter().any(|(l, _)| l.finish == ext), "{era:?}");
                assert!(
                    looks.iter().any(|(l, _)| l.finish == Finish::Matte),
                    "{era:?}"
                );
            }
            let meshes = m.meshes();
            for (i, (c, _)) in meshes.iter().enumerate() {
                assert!(
                    meshes[..i].iter().all(|(d, _)| d != c),
                    "{era:?} {lod:?} duplicate colour {c:?}"
                );
            }
        }
    }
}
