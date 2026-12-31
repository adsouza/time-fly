use crate::Seat;
use crate::models::{Lod, Model, build};
use crate::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::table::shipped;
fn model(id: &str, year: i32, lod: Lod) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let s = e
        .stages
        .iter()
        .rev()
        .find(|s| s.from <= CalendarYear(year))
        .unwrap();
    build(&s.params, &Seat::default(), lod).expect(id)
}
fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
}
#[test]
fn the_road_gate_portico_and_three_aqueduct_tiers_keep_their_openings() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let gard = model("pont-du-gard", 2026, lod);
        for p in [
            Vec3::new(-16.5, 10., 0.),
            Vec3::new(-16.5, 30., 0.),
            Vec3::new(-16.48, 44., 0.),
        ] {
            assert!(!hits(&gard, p), "{lod:?} {p}");
        }
        assert!(hits(&gard, Vec3::new(-31., 10., 0.)));
        assert!(hits(&gard, Vec3::new(0., 21.4, -5.9)));
        assert!(!hits(
            &model("pont-du-gard", 526, lod),
            Vec3::new(0., 21.4, -5.9)
        ));
        assert!(!hits(&model("red-fort", 1776, lod), Vec3::new(0., 4., 0.)));
        assert!(!hits(
            &model("petra-treasury", 526, lod),
            Vec3::new(0., 8., 2.)
        ));
        assert!(hits(
            &model("ziggurat-of-ur", -2000, lod),
            Vec3::new(0., 24., -10.)
        ));
        assert!(!hits(
            &model("ziggurat-of-ur", 2026, lod),
            Vec3::new(0., 24., -10.)
        ));
        assert!(hits(&model("shwedagon", 1776, lod), Vec3::new(0., 90., 0.)));
        assert!(!hits(
            &model("shwedagon", 1768, lod),
            Vec3::new(0., 90., 0.)
        ));
    }
}
#[test]
fn the_river_monuments_fit_their_reservations() {
    for e in shipped()
        .entries
        .iter()
        .filter(|e| (64..=69).contains(&e.rank))
    {
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&s.params, &Seat::default(), lod).expect(&e.id);
                assert!(!m.colliders.is_empty());
                for p in m.triangles().flatten() {
                    assert!(
                        p.is_finite()
                            && p.x.abs() as f64 <= e.footprint.rect[0] * 0.5 + 0.1
                            && p.z.abs() as f64 <= e.footprint.rect[1] * 0.5 + 0.1,
                        "{} {} {p}",
                        e.id,
                        s.from
                    );
                }
            }
        }
    }
}
