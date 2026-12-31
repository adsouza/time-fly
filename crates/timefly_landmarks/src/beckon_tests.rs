use crate::beckon::{Beckoner, OVER_M, Sign, WayIn};
use crate::doors_tests::{ENTERABLE, lit};
use crate::interiors::probe::hits;
use crate::models::Model;
use crate::prelude::*;

#[test]
fn every_enterable_building_beckons_from_the_open_before_an_entrance() {
    for &(id, _) in ENTERABLE {
        for m in lit(id) {
            let b = Beckoner::of(&m).unwrap_or_else(|| panic!("{id} has no way in"));
            for &(way, hover) in &b.ways {
                assert!(
                    !hits(&m.colliders, hover, 0.5),
                    "{id}: {hover} is in a wall"
                );
                let off = way.distance(hover);
                assert!((4.0..=46.0).contains(&off), "{id}: {hover} for {way}");
                // The fly on its way in from the front.
                let out = ((hover - way) * Vec3::new(1.0, 0.0, 1.0)).normalize();
                let far = b.eye(way + out * 5_000.0, 0.0);
                assert_eq!((far.at, far.shows, far.arrow), (b.over, 1.0, 0.0), "{id}");
                let near = b.eye(way + out * 150.0, 0.0);
                assert_eq!((near.shows, near.arrow), (1.0, 1.0), "{id}");
                let doors = crate::doors::OPENS_M;
                assert_eq!(b.eye(way + out * (doors + 1.0), 0.0).shows, 0.0, "{id}");
            }
        }
    }
}

#[test]
fn a_spade_beckons_into_the_mines_and_an_eye_into_every_building() {
    let mines: Vec<_> = ENTERABLE
        .iter()
        .filter(|(id, _)| {
            lit(id)
                .iter()
                .all(|m| Beckoner::of(m).unwrap().eye(Vec3::ZERO, 0.0).sign == Sign::Spade)
        })
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(
        mines,
        [
            "zipaquira-salt-cathedral",
            "wieliczka-salt-mine",
            "khewra-salt-mine",
            "turda-salt-mine",
            "hallstatt-salt-mine",
            "naica-mine",
            "cerro-rico-mine",
            "llechwedd-slate-mine",
            "iwami-ryugenji-mabu",
            "pommery-chalk-cellars",
            "spiennes-flint-mines",
            "gonabad-qanat",
            "old-timers-mine",
            "st-elijah-coober-pedy"
        ]
    );
    for &(id, _) in ENTERABLE {
        assert_eq!(crate::is_mine(id), mines.contains(&id), "{id}");
    }
}

#[test]
fn a_spade_with_no_arrow_hangs_over_a_mine_with_no_way_in() {
    let b = Beckoner::over_works(&Model::default(), 200.0);
    let eye = |x: f32, y: f32| b.eye(Vec3::new(x, y, 0.0), 0.0);
    for (x, y) in [(5_000.0, 300.0), (310.0, 10.0), (0.0, 400.0)] {
        let far = eye(x, y);
        assert_eq!((far.at, far.shows), (Vec3::Y * OVER_M, 1.0), "{x}, {y}");
        assert_eq!((far.arrow, far.sign), (0.0, Sign::Spade));
    }
    // Gone for a fly at the rim, low over the works or down in the pit.
    for (x, y) in [(270.0, 10.0), (0.0, 80.0), (0.0, -150.0)] {
        assert_eq!(eye(x, y).shows, 0.0, "{x}, {y}");
    }
}

#[test]
fn the_eye_rises_over_a_ramp_only() {
    let hover = |id: &str| {
        let m = &lit(id)[0];
        m.ways_in[0].hover(&m.colliders).y
    };
    // Over the plaza, not down in the ramp with the door.
    assert!(hover("brasilia-cathedral") > 5.0);
    let lifted: Vec<_> = ENTERABLE
        .iter()
        .filter(|(id, _)| {
            lit(id).iter().any(|m| {
                let up = |w: &WayIn| w.y[0] + (0.7 * (w.y[1] - w.y[0])).min(12.0);
                m.ways_in
                    .iter()
                    .any(|w| w.hover(&m.colliders).y > up(w) + 0.5)
            })
        })
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(lifted, ["brasilia-cathedral"]);
}

#[test]
fn the_eye_stays_away_while_a_door_is_open_or_the_fly_inside() {
    let b = Beckoner::of(&lit("st-peters-basilica")[0]).unwrap();
    let fly = Vec3::new(0.0, 60.0, 600.0);
    assert_eq!(b.eye(fly, 0.0).shows, 1.0);
    assert_eq!(b.eye(fly, 0.4).shows, 0.0);
    for lamp in &b.lamps {
        assert_eq!(b.eye(lamp.at, 0.0).shows, 0.0);
    }
}
