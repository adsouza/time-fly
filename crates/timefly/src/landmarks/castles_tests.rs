use super::models::{Lod, Model, build};
use crate::landmarks::Seat;
use bevy::prelude::*;
use timefly_core::landmarks::table::shipped;

fn model(id: &str, year: i32, lod: Lod) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let s = e.stages.iter().rev().find(|s| s.from <= year).unwrap();
    build(&s.params, &Seat::default(), lod).unwrap()
}
fn hit(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
}
#[test]
fn courts_cross_arms_and_tower_heights_follow_their_sites() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let g = model("lalibela-giyorgis", 2026, lod);
        assert!(hit(&g, Vec3::new(0., 8., 5.)));
        assert!(!hit(&g, Vec3::new(5., 8., 5.)));
        assert!(!hit(
            &model("alhambra-charles-v", 2026, lod),
            Vec3::new(0., 3., 0.)
        ));
        assert!(!hit(
            &model("alhambra-myrtles", 2026, lod),
            Vec3::new(0., 3., 0.)
        ));
        assert!(!hit(&model("temple-of-heaven", 1889, lod), Vec3::Y * 20.));
        assert!(hit(&model("temple-of-heaven", 1896, lod), Vec3::Y * 20.));
        assert!(!hit(&model("himeji", 1526, lod), Vec3::Y * 38.));
        assert!(hit(&model("himeji", 1776, lod), Vec3::Y * 38.));
    }
}
#[test]
fn the_fortified_halls_fit_their_reservations() {
    for e in shipped()
        .entries
        .iter()
        .filter(|e| (54..=58).contains(&e.rank))
    {
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&s.params, &Seat::default(), lod).unwrap();
                assert!(!m.colliders.is_empty());
                for p in m.triangles().flatten() {
                    assert!(
                        p.is_finite()
                            && p.x.abs() as f64 <= e.footprint.rect[0] * 0.5 + 0.01
                            && p.z.abs() as f64 <= e.footprint.rect[1] * 0.5 + 0.01,
                        "{} {} {p}",
                        e.id,
                        s.from
                    );
                }
            }
        }
    }
}
