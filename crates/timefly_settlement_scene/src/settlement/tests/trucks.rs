use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_settlement::ranking::Ranking;

use timefly_core::transport::trucks::liveries::LIVERIES;
use timefly_settlement::trucks::PAINTS;

use super::*;
use crate::application::flight::FlyState;
use crate::scene::obstacles::mobile::{self, Mobile};
use crate::settlement::scene_tests;
use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};

const ROAD_M: f32 = 3.0;

/// A highway from west to east through the tiles about the fly, each with its own piece.
fn highway(app: &mut App) {
    let mut start = -12_000.0f32;
    while start < 12_000.0 {
        let key = SettlementTileKey::containing(DVec2::new(f64::from(start) + 1.0, 1.0));
        let rect = key.rect();
        let end = (rect.min_m[0] + rect.size_m) as f32;
        let points = [start, end].map(|x| [x, 0.0, ROAD_M, ROAD_M + 0.6]);
        let mut layout = TileLayout::default();
        layout.survey.highways = Arc::new(vec![Stretch {
            points: points.to_vec(),
            half_m: 6.0,
            lanes: 3,
            two_way: false,
            ramp: false,
            deck: false,
        }]);
        let entity = app.world_mut().spawn(Transform::default()).id();
        let tile = ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity,
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
        start = end;
    }
}

/// A region outside New York in `year`, with the fly over a highway.
fn app(year: i32) -> App {
    app_at(40.7, -74.1, year)
}

fn app_at(lat: f64, lon: f64, year: i32) -> App {
    let grid = scene_tests::region(lat, lon, year, |_, _| ROAD_M);
    let mut app = scene_tests::scene_app(&grid);
    app.init_resource::<SettlementTiles>()
        .init_resource::<Trucks>()
        .init_resource::<Looks>()
        .init_resource::<Assets<Image>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(FlyState {
            pos_m: DVec3::Y * 30.0,
            ..default()
        })
        .init_resource::<Mobile>()
        .add_systems(Update, (drive, mobile::collect).chain());
    highway(&mut app);
    app
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&C>();
    all.iter(app.world()).count()
}

fn present() -> i32 {
    timefly_core::deep_time::PRESENT_YEAR_CE
}

#[test]
fn trucks_drive_east_on_the_road_and_leave_with_the_region() {
    let mut app = app(present());
    let mut first: HashMap<u32, DVec3> = HashMap::new();
    let mut far = 0.0f64;
    let mut solid = Vec::new();
    for _ in 0..600 {
        app.update();
        solid.extend(scene_tests::moving_box_feet(app.world().resource()));
        for (id, _, pose) in app.world().resource::<Trucks>().poses() {
            // The right edge is the lower one.
            assert!((f64::from(ROAD_M)..3.6).contains(&pose.at.y), "{pose:?}");
            assert!(pose.at.z >= -0.01 && pose.ahead.x > 0.99 && pose.right.y < -0.03);
            let start = *first.entry(id).or_insert(pose.at);
            far = far.max(pose.at.x - start.x);
        }
    }
    let trucks = app.world().resource::<Trucks>().poses().count();
    assert!(trucks > 5, "{trucks}");
    assert!(far > 500.0, "{far}");
    assert_eq!(count::<Body>(&mut app), 2 * trucks);
    assert_eq!(count::<Spottable>(&mut app), trucks);
    assert_eq!(count::<SoundLoop>(&mut app), HEARD);
    // What the fly bumps into stands on the road too.
    assert!(!solid.is_empty());
    for foot in solid {
        assert!((ROAD_M - 0.2..ROAD_M + 1.8).contains(&foot), "{foot}");
    }
    // The bodies stand on the road, their roofs up.
    let mut bodies = app.world_mut().query_filtered::<&Transform, With<Body>>();
    for at in bodies.iter(app.world()) {
        assert!(at.up().y > 0.99 && at.right().x > 0.99, "{at:?}");
    }

    app.world_mut().remove_resource::<TerrainScene>();
    app.update();
    assert_eq!(count::<Body>(&mut app), 0);
    assert_eq!(count::<ScatterAnchor>(&mut app), 0);
}

#[test]
fn cars_that_drive_themselves_go_among_the_trucks_of_los_angeles() {
    let mut app = app_at(34.05, -118.25, present());
    for _ in 0..600 {
        app.update();
        for (_, pose) in app.world().resource::<Trucks>().cars() {
            assert!((f64::from(ROAD_M)..3.6).contains(&pose.at.y), "{pose:?}");
        }
    }
    let trucks = app.world().resource::<Trucks>().poses().count();
    let cars = app.world().resource::<Trucks>().cars().count();
    assert!(trucks > 5 && cars > 3, "{trucks} {cars}");
    assert_eq!(count::<Body>(&mut app), 2 * trucks + cars);
    assert_eq!(count::<super::super::buses::Spins>(&mut app), cars);
    // Both axles of a car are on the road, and its middle is between them.
    let trucks = app.world().resource::<Trucks>();
    let land = trucks.land.as_ref().unwrap();
    let car = land.fleet.of(true).next().unwrap();
    let front = car.rig().tractor.at;
    let ahead = (front - middle(car).at).dot(car.rig().tractor.ahead);
    assert!((1.0..2.0).contains(&ahead), "{ahead}");

    app.world_mut().remove_resource::<TerrainScene>();
    app.update();
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn no_truck_drives_in_another_year() {
    let mut app = app(1991);
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn every_company_has_trucks_in_every_colour() {
    let n = PAINTS.len();
    for (company, livery) in LIVERIES.iter().enumerate() {
        let theirs = (0..600).filter(|&id| liveries::of(id) == company);
        let paints: std::collections::BTreeSet<_> = theirs.map(|id| paint(id, n)).collect();
        assert_eq!(paints.len(), n, "{}", livery.name);
    }
}
