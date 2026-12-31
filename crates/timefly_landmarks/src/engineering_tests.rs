use crate::models::{Lod, build};
use crate::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::table::shipped;

fn ring_point(r: f32, y: f32, a: f32) -> Vec3 {
    Vec3::new(r * a.cos(), y, r * a.sin())
}

fn check_stages(ranks: &[u32]) {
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
        let s = entry
            .stages
            .iter()
            .rev()
            .find(|s| s.from <= CalendarYear(year))
            .unwrap();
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
    assert!(!check("lincoln-memorial", 2026, Vec3::new(0., 12., -20.)));
    assert!(check("lincoln-memorial", 2026, Vec3::new(0., 12., -30.)));
    for p in [Vec3::new(18., 10., 0.), Vec3::new(0., 10., 8.)] {
        assert!(!check("arc-de-triomphe", 2026, p));
    }
    assert!(check("arc-de-triomphe", 2026, Vec3::new(15., 10., 8.)));
}
