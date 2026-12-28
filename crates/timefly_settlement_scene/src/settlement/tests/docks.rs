use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::application::flight::FlyState;
use crate::settlement::scene_tests;

/// The region of Port Elizabeth, New Jersey, in `year`, with the fly over the sea off its shore.
fn app(year: i32) -> App {
    let grid = scene_tests::region(40.677, -74.147, year, |_, _| 3.0);
    let mut app = scene_tests::scene_app(&grid);
    app.init_resource::<Docks>()
        .init_resource::<Looks>()
        .init_resource::<Assets<Image>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            500,
        )))
        .insert_resource(FlyState {
            pos_m: DVec3::Y * 60.0,
            ..default()
        })
        .add_systems(Update, work);
    app
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&C>();
    all.iter(app.world()).count()
}

#[test]
fn a_port_works_while_its_region_is_shown() {
    let mut app = app(1974);
    for _ in 0..40 {
        app.update();
    }
    let docks = app.world().resource::<Docks>();
    let land = docks.land.as_ref().unwrap();
    let shown = land.shown.len();
    assert!(shown > 1 && shown <= MOST, "{shown}");
    let busy = land.shown.values().find(|s| !s.cranes.is_empty()).unwrap();
    let crane = &busy.cranes[0];
    let watched = [crane.lifts[0].frame, crane.trucks[0][1], crane.trucks[1][0]];
    let at = |app: &App| watched.map(|e| app.world().get::<Transform>(e).unwrap().translation);
    let before = at(&app);
    for _ in 0..50 {
        app.update();
    }
    for (a, b) in before.iter().zip(at(&app)) {
        assert!(a.distance(b) > 1.0, "{a} {b}");
    }
    assert_eq!(count::<Body>(&mut app), shown);

    app.world_mut().remove_resource::<TerrainScene>();
    app.update();
    assert_eq!(
        count::<Body>(&mut app) + count::<ScatterAnchor>(&mut app),
        0
    );
}

#[test]
fn there_are_no_container_docks_before_containers() {
    let mut app = app(1950);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(count::<ScatterAnchor>(&mut app), 0);
}
