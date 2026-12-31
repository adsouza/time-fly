use super::models::{Lod, Model};
use crate::Seat;
use crate::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table::shipped;
fn model(id: &str, year: i32, lod: Lod) -> Model {
    let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
    let s = e
        .stages
        .iter()
        .rev()
        .find(|s| s.from <= CalendarYear(year))
        .unwrap();
    match &s.params {
        Params::SteppedEarthwork(p) => super::ancient_monuments::build(p, &Seat::default(), lod),
        other => panic!("unexpected params for {id}: {other:?}"),
    }
    .expect(id)
}
fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
}
#[test]
fn temple_roofs_and_the_conical_tower_rise_above_their_precincts() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let tower = model("great-zimbabwe", 2026, lod);
        assert!(hits(&tower, Vec3::new(-33.3, 8., 16.)));
        assert!(!hits(&tower, Vec3::new(0., 5., 0.)));
        assert!(!hits(&model("cholula", 1526, lod), Vec3::new(5., 75., 0.)));
        assert!(hits(&model("cholula", 2026, lod), Vec3::new(5., 75., 0.)));
        assert!(hits(
            &model("tikal-temple-i", 2026, lod),
            Vec3::new(-2., 45., 0.)
        ));
        assert!(hits(&model("djoser", -2000, lod), Vec3::Y * 57.));
    }
}
#[test]
fn the_ancient_centres_build_at_each_stage_and_distance() {
    for e in shipped()
        .entries
        .iter()
        .filter(|e| (59..=62).contains(&e.rank))
    {
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = match &s.params {
                    Params::SteppedEarthwork(p) => {
                        super::ancient_monuments::build(p, &Seat::default(), lod)
                    }
                    Params::TaludTablero(p) => super::mesoamerica::talud_tablero(p, lod),
                    other => panic!("unexpected params for {}: {other:?}", e.id),
                }
                .expect(&e.id);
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
