use super::super::tests::{at, occupied};
use super::*;

fn top(id: &str, year: i32) -> f32 {
    at(id, year)
        .triangles()
        .flatten()
        .fold(0., |top, p| top.max(p.y))
}

#[test]
fn a_ring_counts_its_corners_once() {
    let ring = olympia::ZEUS.ring();
    assert_eq!(ring.len(), 34);
    // Round from the front's corner at -z: the front, a flank, the back and the other flank.
    assert!(ring[0].x > 0. && ring[0].y < 0.);
    assert!(ring[5].x > 0. && ring[5].y > 0.);
    assert!(ring[17].x < 0. && ring[17].y > 0.);
    assert!(ring[22].x < 0. && ring[22].y < 0.);
    let half = Vec2::from(olympia::ZEUS.floor) * 0.5;
    assert!(ring.iter().all(|p| p.abs().cmple(half).all()));
}

#[test]
fn the_fly_can_visit_zeus_through_his_open_door() {
    let m = at("olympia-zeus-temple", 1);
    let y = olympia::ZEUS.floor_m() + 3.;
    // Up the middle from the porch to the feet of the statue, and out again between columns.
    for i in 0..=80 {
        let x = -8. + 0.6 * i as f32;
        assert!(!occupied(&m, x, y, 0.), "blocked at {x}");
    }
    assert!(occupied(&m, -13.4, y, 0.));
    // The walls and the columns are solid.
    assert!(occupied(&m, 0., y, 7.9));
    let corner = olympia::ZEUS.ring()[0];
    assert!(occupied(&m, corner.x, y, corner.y));
}

#[test]
fn temples_fall_and_columns_rise_again() {
    assert!(top("olympia-zeus-temple", 1) > 19.);
    assert!(top("olympia-zeus-temple", 1950) < 5.);
    assert!(top("olympia-zeus-temple", 2026) > 11.);
    assert!(top("delphi-apollo-temple", 1) > 18.);
    assert!(top("delphi-apollo-temple", 1929) < 10.);
    assert!(top("samos-heraion", 2026) > 10.);
    // The hall burnt by the Romans gets part of its court back.
    assert!(top("aigai-palace", 2010) < 3.);
    assert!(top("aigai-palace", 2026) > 7.);
}

#[test]
fn theatres_step_down_to_an_open_floor() {
    for (id, year, centre) in [
        ("epidaurus-theatre", 2026, epidaurus::THEATRE.centre_x),
        ("philippi-theatre", 2026, 16.),
        ("delphi-theatre", 2026, 6.),
    ] {
        let m = at(id, year);
        assert!(!occupied(&m, centre, 2., 0.), "{id}");
        assert!(!occupied(&m, centre - 20., 12.5, 0.), "{id}");
        // Halfway up the seats there is ground underfoot.
        assert!(occupied(&m, centre - 18., 1., 0.), "{id}");
    }
}

#[test]
fn nine_lions_sat_by_the_lake_and_one_is_in_venice() {
    let lions = |year| {
        let m = at("delos-lions", year);
        m.colliders
            .iter()
            .filter(|c| (c.half.z - 0.8).abs() < 1e-3)
            .count()
    };
    assert_eq!(lions(-500), 9);
    assert_eq!(lions(2026), 8);
}

#[test]
fn the_colossus_stands_for_fifty_years_and_lies_for_eight_centuries() {
    // 70 cubits of bronze on 15 m of marble, and a crown of rays.
    assert!((48.5..52.).contains(&top("colossus-of-rhodes", -230)));
    let m = at("colossus-of-rhodes", -230);
    // Up his trunk, and out past his feet on the pedestal.
    assert!(occupied(&m, 0., 15.5 + 22., 0.));
    assert!(!occupied(&m, 6., 15.5 + 22., 0.));
    let m = at("colossus-of-rhodes", 640);
    // Only his shins are left up there. His body lies behind.
    assert!(top("colossus-of-rhodes", 640) < 27.);
    assert!(!occupied(&m, 0., 15.5 + 22., 0.));
    assert!(occupied(&m, -28., 2., 0.));
    assert!(top("colossus-of-rhodes", 700) < 4.);
}
