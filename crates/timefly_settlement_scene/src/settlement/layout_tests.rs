//! The settlement layout's tests that need the game: flying through surveyed bridges, the water
//! the piers stand in, and the rail beds under elevated roads' columns. The layout itself is
//! `timefly_settlement`'s, which tests the rest.

use std::collections::HashMap;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_landmarks::geometry::Builder;
use timefly_settlement::reach::SHORE_HEIGHT_M;
use timefly_settlement::roads;
use timefly_settlement::survey::{Pack, Survey};
use timefly_settlement::test_support::{elevated_span, flat_source_at, road_obstacles};
use timefly_settlement::tiles::SettlementTileKey;

#[test]
fn los_angeles_survey_keeps_ordinary_and_second_level_bridges_flyable() {
    use crate::fly_camera::{FlyState, sweep_fly};
    use timefly_core::deep_time::YearCe;
    use timefly_core::settlement::city::survey::nearby_modern_road_frames;

    // Use the shipped centre lines and MR2 levels. A flat test field
    // isolates deck height from changes in the terrain generation.
    let (lat, lon) = (34.044, -118.28);
    let source = flat_source_at(lat, lon, 30.);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let assets =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/modern-roads");
    let mut found = [false; 2];
    for id in nearby_modern_road_frames(lat, lon, 0.015, YearCe(2026.)) {
        let pack = Pack::parse(&std::fs::read(assets.join(format!("{id}.rds"))).unwrap()).unwrap();
        for frame in &pack.0 {
            for road in frame.road_rows().unwrap() {
                let (i, lift) = match road.id {
                    1_483_566_852 => (0, 12.8),
                    1_759_630_532 => (1, 6.4),
                    _ => continue,
                };
                let mut survey = Survey::default();
                let mut network = roads::Network::default();
                road.project(&source, key, &mut survey, &mut network, false, None);
                while network.pending() {
                    network.step(&source, key, &mut survey);
                }
                survey.finish_roof_paint();
                let mut obstacles = Vec::new();
                let mut meshes = HashMap::new();
                for chunk in survey.chunks.values() {
                    for span in &chunk.freeways {
                        span.draw(
                            DVec2::ZERO,
                            &mut meshes,
                            &mut Builder::default(),
                            &mut obstacles,
                        );
                    }
                }
                // Pick a full-height panel between columns and fly across
                // the whole width perpendicular to the centre line.
                for o in &obstacles {
                    let Obstacle::Slab { top: [a, b, c], .. } = *o else {
                        continue;
                    };
                    if (a.y - 30.23 - lift).abs() > 0.02 || a.distance(b) < 5. {
                        continue;
                    }
                    let axis = (b - a).normalize();
                    let across = axis.cross(Vec3::Y).as_dvec3();
                    let centre = (a + c).as_dvec3() * 0.5;
                    let start = DVec3::new(centre.x, 32., centre.z) - across * 13.;
                    let (fly, hit) = sweep_fly(
                        FlyState {
                            pos_m: start,
                            ..default()
                        },
                        across * 26.,
                        1.,
                        false,
                        |_, _| 30.,
                        &obstacles,
                    );
                    if hit.is_none()
                        && fly.pos_m.distance(start + across * 26.) < 0.001
                        && o.holds(centre, 0.1)
                    {
                        found[i] = true;
                        break;
                    }
                }
            }
        }
    }
    assert_eq!(found, [true, true]);
}

#[test]
fn bridge_flight_clears_water_hits_the_deck_and_avoids_the_piers() {
    use crate::fly_camera::{FlyState, sweep_fly};
    use timefly_core::flight::obstacles::sweep_share;
    // Equatorial, east-west over twelve metres of water. The 16 m grid
    // station falls on a very short row. The next bay is open.
    let source = flat_source_at(0., 0., -12.);
    let boxes = road_obstacles(
        &source,
        0,
        &[
            "[1,1900,2027,8,1,1,0,0,[[1000,-1000],[1300,-1000]]]",
            "[1,1900,2027,8,1,1,0,0,[[1300,-1000],[1800,-1000]]]",
            "[1,1900,2027,8,1,1,0,0,[[1800,-1000],[9000,-1000]]]",
        ],
    );
    let fly = |p, velocity| {
        sweep_fly(
            FlyState {
                pos_m: p,
                ..default()
            },
            velocity,
            1.,
            false,
            |_, _| 0.,
            &boxes,
        )
    };
    let start = DVec3::new(31., 2., 2.);
    let through = DVec3::Z * 18.;
    let (end, hit) = fly(start, through);
    assert!(hit.is_none() && end.pos_m.distance(start + through) < 1e-5);
    assert_eq!(sweep_share(start, start + through, 0.3, &boxes), 1.);
    for (p, v) in [
        (DVec3::new(16., 2., 2.), through),
        (DVec3::new(31., 2., 11.), DVec3::Y * 8.),
        (DVec3::new(31., 10., 11.), -DVec3::Y * 8.),
        (DVec3::new(31., 7., 2.), through),
    ] {
        assert!(fly(p, v).1.is_some(), "missed {p} {v}");
        assert!(sweep_share(p, p + v, 0.3, &boxes) < 1.);
    }
    assert!(
        boxes
            .iter()
            .any(|o| o.holds(DVec3::new(16., -11., 11.), 0.1))
    );
}

#[test]
fn freeway_checks_the_rotated_cap_and_the_grade_at_the_crossing() {
    let span = elevated_span();
    let mut obstacles = Vec::new();
    let support = span
        .draw(
            DVec2::ZERO,
            &mut HashMap::new(),
            &mut Builder::default(),
            &mut obstacles,
        )
        .unwrap();
    assert!(obstacles.iter().all(|o| matches!(o, Obstacle::Slab { .. })));
    let blocked = |a, b| {
        let mut rails = crate::railways::RailBeds::default();
        rails.add(a, b);
        support.blocked(|c, h, yaw| rails.overlaps_box(c, h, yaw))
    };
    // The cap runs along Z. The shaft alone misses this elevated line.
    assert!(blocked(Vec3::new(-15., 8., 6.), Vec3::new(15., 8., 6.)));
    assert!(!blocked(Vec3::new(6., 8., -15.), Vec3::new(6., 8., 15.)));
    assert!(!blocked(Vec3::new(-15., 0., 6.), Vec3::new(15., 0., 6.)));
    assert!(!blocked(Vec3::new(-20., 8., 0.), Vec3::new(20., 28., 0.)));
    assert!(blocked(Vec3::new(20., 16., 0.), Vec3::new(-20., 0., 0.)));
}

/// A surveyed deck's least height over the water stays above the drawn water's pull, so no
/// pier deck dips into it (the deck's own levels are `timefly_settlement::survey`'s test).
#[test]
fn the_shore_step_clears_the_water_pull() {
    assert!(SHORE_HEIGHT_M > crate::water::water_pull_m(1000., 1.));
}
