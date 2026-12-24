use super::super::tests::{at, occupied};
use super::airframes::Gear;
use super::carrier::FLIGHT_DECK;
use super::decks::{FIRST_YEARS, HELICOPTERS, PIER, TODAY};
use super::*;
use crate::interiors::probe::blocked;

const ID: &str = "newyorkcity-intrepid";

/// A point of the carrier's own frame in the landmark's.
fn aboard(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x + CARRIER_AT.x, y, z + CARRIER_AT.y)
}

/// The machine alone, standing on the ground at the origin.
fn alone(p: &Parked) -> Model {
    airframes::build(p, Lod::Full)
}

/// How far a model reaches along each axis.
fn extent(m: &Model) -> (Vec3, Vec3) {
    m.triangles()
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

#[test]
fn every_aircraft_stands_on_its_wheels() {
    for p in TODAY.iter().chain(FIRST_YEARS).chain(PIER) {
        let (lo, hi) = extent(&alone(p));
        assert!(lo.y.abs() < 0.12, "at {:?}: foot {}", p.at, lo.y);
        assert!(hi.y > 2.5 && hi.y < 13., "at {:?}: top {}", p.at, hi.y);
    }
}

#[test]
fn no_parked_aircraft_run_into_each_other() {
    // Rotors and folded wings may pass over a neighbour, so compare the fuselages alone.
    for deck in [TODAY, FIRST_YEARS] {
        let bodies: Vec<Vec<Vec2>> = deck
            .iter()
            .map(|p| {
                let way = Vec2::from_angle(p.yaw.to_radians());
                p.craft
                    .body
                    .iter()
                    .flat_map(|(_, sections)| sections.iter())
                    .map(|s| Vec2::from(p.at) + way * s[0])
                    .collect()
            })
            .collect();
        for (i, a) in bodies.iter().enumerate() {
            for (j, b) in bodies.iter().enumerate().skip(i + 1) {
                let gap = a
                    .iter()
                    .flat_map(|p| b.iter().map(|q| p.distance(*q)))
                    .fold(f32::MAX, f32::min);
                assert!(gap > 1.8, "{i} and {j}: {gap}");
            }
        }
    }
}

#[test]
fn every_wheel_and_skid_is_on_the_flight_deck() {
    for (year, deck) in [(1991, FIRST_YEARS), (2026, TODAY)] {
        let m = at(ID, year);
        for p in deck {
            let feet: Vec<Vec2> = match &p.craft.gear {
                Gear::Wheels(wheels) => wheels
                    .iter()
                    .flat_map(|w| [Vec2::new(w[0], w[1]), Vec2::new(w[0], -w[1])])
                    .collect(),
                &Gear::Skids([x0, x1, z, _]) => {
                    vec![
                        Vec2::new(x0, z),
                        Vec2::new(x1, z),
                        Vec2::new(x0, -z),
                        Vec2::new(x1, -z),
                    ]
                }
            };
            for foot in feet {
                let q = Vec2::from(p.at) + Vec2::from_angle(p.yaw.to_radians()).rotate(foot);
                let q = aboard(q.x, FLIGHT_DECK - 0.5, q.y);
                assert!(
                    occupied(&m, q.x, q.y, q.z),
                    "{year}: {:?} foot at {q}",
                    p.at
                );
            }
        }
    }
}

#[test]
fn helicopters_stand_on_deck_in_both_years() {
    let count = |deck: &[Parked]| {
        deck.iter()
            .filter(|p| HELICOPTERS.iter().any(|h| std::ptr::eq(*h, p.craft)))
            .count()
    };
    assert_eq!(count(TODAY), 4);
    assert_eq!(count(FIRST_YEARS), 4);
    for h in HELICOPTERS {
        assert!(!h.rotors.is_empty());
    }
}

#[test]
fn growler_stays_and_edson_leaves() {
    let bow = |year| occupied(&at(ID, year), EDSON_AT.x + 10., 2., EDSON_AT.y);
    assert!(bow(1991));
    assert!(!bow(2026));
    for year in [1991, 2026] {
        assert!(occupied(&at(ID, year), GROWLER_AT.x, 0.5, GROWLER_AT.y));
        assert!(!occupied(&at(ID, 1983), GROWLER_AT.x, 0.5, GROWLER_AT.y));
    }
}

#[test]
fn the_fly_can_enter_the_shuttles_tent() {
    let m = at(ID, 2026);
    // From over the deck abaft the tent's mouth to beside the shuttle's nose, clear of its wing.
    assert_eq!(
        blocked(
            &m,
            aboard(-54., FLIGHT_DECK + 13., -1.6),
            aboard(-66., FLIGHT_DECK + 13., -1.6)
        ),
        None
    );
    assert!(occupied(
        &m,
        CARRIER_AT.x - 90.,
        FLIGHT_DECK + 5.4,
        CARRIER_AT.y - 1.6
    ));
}

#[test]
fn the_water_between_the_ship_and_the_piles_is_open() {
    let m = at(ID, 2026);
    assert_eq!(
        blocked(&m, Vec3::new(-140., -3., 9.4), Vec3::new(120., -3., 9.4)),
        None
    );
}
