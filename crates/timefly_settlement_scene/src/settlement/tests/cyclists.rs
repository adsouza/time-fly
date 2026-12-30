use std::sync::Arc;
use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::PRESENT_YEAR_CE;
use timefly_settlement::ranking::Ranking;
use timefly_settlement::roads::freeway::Span;
use timefly_settlement::survey::{CHUNK_M, Chunk};

use super::*;
use crate::application::flight::FlyState;
use crate::settlement::scene_tests;
use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};

const GROUND_M: f32 = 3.0;
const PATH_M: f32 = 3.2;

/// A path for both ways, 320 m long and 3 m wide, by where the fly is at first.
fn app(year: i32) -> App {
    let grid = scene_tests::region(40.75, -74.01, year, |_, _| GROUND_M);
    let mut app = scene_tests::scene_app(&grid);
    let fly = FlyState {
        pos_m: DVec3::new(160.0, 10.0, 60.0),
        ..default()
    };
    app.init_resource::<SettlementTiles>()
        .init_resource::<Cyclists>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_resource(fly)
        .add_systems(Update, ride);
    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    for k in 0..32 {
        let (from, to) = (f64::from(k) * 10.0, f64::from(k + 1) * 10.0);
        let middle = DVec2::new((from + to) / 2.0, 50.0);
        let key = SettlementTileKey::containing(middle);
        let survey = &mut layouts.entry(key).or_default().survey;
        let rides = Arc::make_mut(&mut survey.rides);
        for (z, a, b) in [(50.75, from, to), (49.25, to, from)] {
            rides.push(Lane {
                ends: [DVec2::new(a, z), DVec2::new(b, z)],
                over: Over::Road(0.1),
                busy: 2,
                street: false,
            });
        }
        let corner = |x: f64, z: f32| Vec3::new(x as f32, PATH_M, z);
        let paved = [(from, 48.5), (to, 48.5), (to, 51.5), (from, 51.5)];
        let strip = Span::ordinary(paved.map(|(x, z)| corner(x, z)), [50; 3], None);
        let cell = (middle / CHUNK_M).floor().as_ivec2();
        let chunk: &mut Chunk = Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default();
        chunk.freeways.push(strip);
    }
    for (key, layout) in layouts {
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
    }
    app
}

fn run(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn drawn(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&ScatterAnchor>();
    all.iter(app.world()).count()
}

/// People ride the path near the fly, on its surface, and their legs go round.
#[test]
fn people_ride_near_the_fly() {
    let mut app = app(PRESENT_YEAR_CE);
    run(&mut app, 60);
    let on = drawn(&mut app);
    assert!((5..=MOST).contains(&on), "{on}");
    let riding = app.world().resource::<Cyclists>().local.as_ref().unwrap();
    let id = riding.riders.riders[0].id;
    let (body, legs) = (riding.drawn[&id].body, riding.drawn[&id].parts.clone());
    let at = |app: &App, e: Entity| *app.world().get::<Transform>(e).unwrap();
    let before = at(&app, body);
    let mut moved = 0.0_f32;
    let still: Vec<Transform> = legs.iter().map(|l| at(&app, l.0)).collect();
    for _ in 0..25 {
        app.update();
        for ((leg, _), was) in legs.iter().zip(&still) {
            moved = moved.max(at(&app, *leg).translation.distance(was.translation));
        }
    }
    let gone = at(&app, body).translation.distance(before.translation);
    assert!((1.0..4.0).contains(&gone), "{gone} m in half a second");
    assert!(moved > 0.15, "{moved}");
    // Past its ends they turn round on the ground.
    let on_path = |r: &&Rider| (5.0..315.0).contains(&r.at.x);
    let riders = app.world().resource::<Cyclists>().riders();
    for rider in riders.filter(on_path) {
        assert!(
            (rider.at.y - f64::from(PATH_M) - 0.1).abs() < 1e-3,
            "{rider:?}"
        );
        assert!((45.0..55.0).contains(&rider.at.z), "{rider:?}");
    }
}

/// They are gone once the fly is high or far, and nobody rode before there were bicycles.
#[test]
fn nobody_rides_far_from_the_fly_or_before_there_were_bicycles() {
    let mut today = app(PRESENT_YEAR_CE);
    run(&mut today, 60);
    assert!(drawn(&mut today) > 0);
    let path = DVec3::new(160.0, 10.0, 60.0);
    for away in [DVec3::Y * 300.0, DVec3::X * 1_000.0] {
        let to = |app: &mut App, p: DVec3| app.world_mut().resource_mut::<FlyState>().pos_m = p;
        to(&mut today, path + away);
        run(&mut today, 2);
        assert_eq!(drawn(&mut today), 0, "{away}");
        to(&mut today, path);
        run(&mut today, 400);
        assert!(drawn(&mut today) > 0, "they come back");
    }
    let mut then = app(1857);
    run(&mut then, 60);
    assert_eq!(drawn(&mut then), 0);
    let mut later = app(1929);
    run(&mut later, 60);
    assert!(drawn(&mut later) > 0);
    let riding = later.world().resource::<Cyclists>().local.as_ref().unwrap();
    assert_eq!(riding.locals.1.year.get(), 1929);
}
