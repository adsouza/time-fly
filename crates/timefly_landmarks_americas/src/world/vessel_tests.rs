use timefly_core::deep_time::YearsBp;
use timefly_core::landmarks::{standing_at, table::shipped};

use super::*;
use crate::interiors::probe::{blocked, hits};

fn at(lod: Lod) -> Model {
    let e = shipped()
        .entries
        .iter()
        .find(|e| e.id == "newyorkcity-vessel")
        .unwrap();
    let stage = standing_at(e, YearsBp::of_year(2026)).unwrap();
    match &stage.params {
        timefly_core::landmarks::params::Params::WorldSite(ws) => {
            crate::world::build(&ws.site, ws.phase.as_deref(), None, lod).unwrap()
        }
        _ => panic!(),
    }
}

#[test]
fn the_published_landings_and_flights_are_all_there() {
    assert_eq!(landings().count(), 80);
    let all: Vec<Flight> = flights().into_iter().chain(plaza_flights()).collect();
    assert_eq!(all.len(), 154);
    for f in &all {
        let (foot, head) = ((f.foot[0] + f.foot[1]) / 2., (f.head[0] + f.head[1]) / 2.);
        assert!((head.y - foot.y - CLIMB).abs() < 1e-3);
        // No steeper than a ship's stair, no shallower than a ramp.
        let slope = CLIMB / (head - foot).xz().length();
        assert!((0.3..1.0).contains(&slope), "{foot} to {head}: {slope}");
    }
}

#[test]
fn every_landing_is_reached_from_two_flights_or_more() {
    let flights = flights();
    for a in landings() {
        let corners = [Rim::Outer, Rim::Atrium]
            .map(|rim| [-1., 1.].map(|sign| a.corner(rim, sign, 0.)))
            .concat();
        let met = flights
            .iter()
            .flat_map(|f| [f.foot[0], f.head[0]])
            .filter(|p| corners.iter().any(|c| c.distance(*p) < 1e-3))
            .count();
        let expected = if a.level == 1 || a.level == LEVELS {
            2
        } else {
            4
        };
        assert_eq!(met, expected, "level {} side {}", a.level, a.side);
    }
}

#[test]
fn it_widens_from_its_foot_to_the_surveyed_outline() {
    let m = at(Lod::Full);
    let reach = |lo: f32, hi: f32| {
        m.triangles()
            .flatten()
            .filter(|p| p.y > lo && p.y < hi)
            .map(|p| p.xz().length())
            .fold(0., f32::max)
    };
    assert!((reach(40., 50.) - 23.4).abs() < 0.2, "{}", reach(40., 50.));
    assert!(reach(PLAZA + 0.1, 1.5) < 10., "{}", reach(PLAZA + 0.1, 1.5));
}

#[test]
fn the_fly_can_climb_the_atrium_and_slip_between_the_landings() {
    let m = at(Lod::Full);
    assert_eq!(
        blocked(&m, Vec3::new(0., 1., 0.), Vec3::new(0., 60., 0.)),
        None
    );
    // Over a third-level landing and under the fifth's, from the air outside to the atrium.
    let y = deck_y(3) + 2.4;
    assert_eq!(
        blocked(&m, Vec3::new(40., y, 0.), Vec3::new(0., y, 0.)),
        None
    );
    let [outer, atrium] = RADII[2];
    let deck = Vec3::new((outer + atrium) / 2., deck_y(3) - 0.5, 0.);
    assert!(hits(&m.colliders, deck, 0.1));
}

#[test]
fn every_inner_handrail_ends_at_a_post_on_the_landing() {
    let posts: Vec<[Vec3; 3]> = at(Lod::Full)
        .triangles()
        .filter(|t| {
            let [a, b, c] = t.map(|p| p.y);
            (a.max(b).max(c) - a.min(b).min(c) - RAIL_M).abs() < 0.05
        })
        .collect();
    for a in landings() {
        for foot in [-1., 1.].into_iter().flat_map(|sign| a.gap(sign)) {
            let near = |p: &Vec3| p.xz().distance(foot.xz()) < 0.05 && p.y > foot.y - 0.05;
            assert!(
                posts.iter().any(|t| t.iter().all(near)),
                "level {} side {}: no post at {foot}",
                a.level,
                a.side
            );
        }
    }
}
