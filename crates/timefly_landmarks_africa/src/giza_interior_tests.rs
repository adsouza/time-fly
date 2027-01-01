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
        interior_pts.push(Vec3::new(82.0, 13.0, Z_MAIN));
        interior_pts.push(Vec3::new(54.0, 15.5, Z_MAIN));
        interior_pts.push(Vec3::new(17.0, 34.8, Z_MAIN));
        whole(&m, &interior_pts);
        if has_mamun(era) {
            whole(
                &m,
                &[
                    Vec3::new(70.2, 8.45, 3.0),
                    Vec3::new(70.2, 8.45, Z_MAIN),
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
        let m = build_era(era, Lod::Full);
        let looks = m.looks();
        assert!(looks.iter().any(|(l, _)| l.finish == ext), "{era:?}");
        assert!(looks.iter().any(|(l, _)| l.finish == Finish::Matte), "{era:?}");
    }
}
