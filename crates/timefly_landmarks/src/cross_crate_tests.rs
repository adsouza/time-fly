//! Cross-crate stage tests covering entries whose ranks or catalogs span multiple landmark crates.

use crate::Seat;
use crate::models::{Lod, build};
use crate::prelude::*;
use timefly_core::landmarks::table::shipped;

#[test]
fn every_strip_of_narrow_land_builds_with_its_street_ends() {
    use timefly_core::landmarks::narrow_land;
    for e in &narrow_land::shipped().entries {
        for s in &e.stages {
            let seat = Seat {
                approach_end_m: Some([0.5, 12.0]),
                ground: None,
            };
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&s.params, &seat, lod)
                    .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.from));
                assert!(m.triangles().count() > 0 && !m.colliders.is_empty());
            }
        }
    }
}

#[test]
fn every_city_building_builds_at_all_distances() {
    use timefly_core::landmarks::city_buildings;
    for e in &city_buildings::shipped().entries {
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&s.params, &Seat::default(), lod)
                    .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.from));
                assert!(m.triangles().count() > 0 && !m.colliders.is_empty());
            }
        }
    }
}

#[test]
fn completed_cultural_sites_have_finite_occupied_shapes_at_all_distances() {
    for e in shipped()
        .entries
        .iter()
        .filter(|e| (124..=129).contains(&e.rank))
    {
        for stage in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&stage.params, &Seat::default(), lod)
                    .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, stage.model()));
                assert!(!m.colliders.is_empty(), "{}", e.id);
                let top = m
                    .triangles()
                    .flatten()
                    .map(|p| p.y)
                    .fold(f32::NEG_INFINITY, f32::max);
                assert!(top > 0.);
                assert!(m.triangles().flatten().all(Vec3::is_finite), "{}", e.id);
            }
        }
    }
}

#[test]
fn task29_stages_fit_their_footprints() {
    for entry in shipped()
        .entries
        .iter()
        .filter(|e| (50..=53).contains(&e.rank))
    {
        for stage in entry.stages.iter().filter(|s| s.state.has_footprint()) {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&stage.params, &Seat::default(), lod).unwrap();
                assert!(
                    m.triangles().flatten().all(|p| p.is_finite()
                        && f64::from(p.x.abs()) <= entry.footprint.rect[0] / 2.
                        && f64::from(p.z.abs()) <= entry.footprint.rect[1] / 2.),
                    "{} {}",
                    entry.id,
                    stage.from
                );
            }
        }
    }
}
