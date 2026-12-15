use super::models::{Lod, Model, build};
use crate::landmarks::Seat;
use bevy::prelude::Vec3;
use timefly_core::landmarks::table::{Entry, shipped};

fn sites() -> impl Iterator<Item = &'static Entry> {
    shipped()
        .entries
        .iter()
        .filter(|e| (45..=49).contains(&e.rank))
}

fn at(id: &str, year: i32) -> Model {
    let stage = sites()
        .find(|e| e.id == id)
        .unwrap()
        .stages
        .iter()
        .rev()
        .find(|s| s.from.chronology() <= year)
        .unwrap();
    build(&stage.params, &Seat::default(), Lod::Full).unwrap()
}

fn hits(m: &Model, p: Vec3) -> bool {
    m.colliders
        .iter()
        .any(|c| ((p - c.centre).abs() - c.half).max_element() <= 0.)
}

#[test]
fn every_task_28_stage_fits_its_reservation_and_builds_at_all_distances() {
    for e in sites() {
        for s in &e.stages {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build(&s.params, &Seat::default(), lod).expect(&e.id);
                assert!(!m.colliders.is_empty());
                let mut triangles = 0;
                for tri in m.triangles() {
                    triangles += 1;
                    for p in tri {
                        assert!(
                            p.is_finite()
                                && f64::from(p.x.abs()) <= e.footprint.rect[0] / 2.
                                && f64::from(p.z.abs()) <= e.footprint.rect[1] / 2.,
                            "{} {} {lod:?} {p}",
                            e.id,
                            s.from
                        );
                    }
                }
                assert!(triangles > 0);
            }
        }
    }
}

#[test]
fn parthenon_peristyle_stays_open_and_the_naos_loses_its_roof() {
    let temple = at("parthenon", -432);
    let ruins = at("parthenon", 1843);
    let small_mosque = at("parthenon", 1776);
    assert!(hits(&temple, Vec3::new(0., 8., 0.)));
    assert!(!hits(&temple, Vec3::new(0., 5., 11.5)));
    assert!(hits(&small_mosque, Vec3::new(4., 5., 0.)));
    assert!(!hits(&ruins, Vec3::new(4., 5., 0.)));
    assert!(!hits(&ruins, Vec3::new(0., 10., -14.1)));
    assert!(hits(&at("parthenon", 1991), Vec3::new(0., 10., -14.1)));
}

#[test]
fn the_tell_covers_the_pillars_and_the_shelter_leaves_the_enclosures_open() {
    let p = Vec3::new(14., 3., -8.);
    assert!(!hits(&at("gobekli-tepe", -9000), p));
    assert!(hits(&at("gobekli-tepe", 1991), p));
    let dig = at("gobekli-tepe", 2026);
    assert!(!hits(&dig, p));
    assert!(hits(&dig, Vec3::new(14., 3., -5.75)));
    assert!(hits(&dig, Vec3::new(0., 9., 0.)));
}

#[test]
fn red_palace_and_summit_hall_follow_their_own_stages() {
    let roof = Vec3::new(-13., 82., -2.);
    assert!(!hits(&at("potala", 1649), roof));
    assert!(hits(&at("potala", 1694), roof));
    let hall = Vec3::new(17., 32., 0.);
    assert!(!hits(&at("monks-mound", 1026), hall));
    assert!(hits(&at("monks-mound", 1150), hall));
    assert!(!hits(&at("monks-mound", 1350), hall));
}
