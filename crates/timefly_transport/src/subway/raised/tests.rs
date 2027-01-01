use super::*;
use crate::fly_camera::FlyState;
use crate::scene::obstacles::SubwayObstacles;
use crate::scene::obstacles::mobile::Body;
use crate::terrain::testkit::{region, scene_app};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::elevated::stations;

/// A region round 170 Street in the Bronx, over which the Jerome Avenue line runs.
fn bronx(year: i32) -> App {
    let grid = region(40.8400, -73.9178, year, |_, _| 5.);
    let basis = grid.spec.frame().basis();
    let decks = Decks::new(&basis, CalendarYear(year), |_| 5.0);
    let mut app = scene_app(&grid);
    app.init_resource::<crate::application::view::Underground>()
        .init_resource::<SubwayObstacles>()
        .init_resource::<crate::application::flight::FlyCarry>()
        .init_resource::<FlyState>()
        .init_resource::<crate::scene::AdSheet>()
        .insert_resource(Time::<()>::default())
        .add_systems(Update, super::super::sync);
    if let Some(decks) = decks {
        app.world_mut().spawn(ElevatedLines {
            decks: Arc::new(decks),
            rails: Arc::default(),
        });
    }
    app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(20., 25., 0.);
    app
}

fn steps(app: &mut App, count: usize, done: impl Fn(&mut App) -> bool) -> bool {
    (0..count).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        let by = std::time::Duration::from_millis(100);
        app.world_mut().resource_mut::<Time>().advance_by(by);
        app.update();
        done(app)
    })
}

#[test]
fn a_station_stands_by_the_fly_and_its_trains_run() {
    let mut app = bronx(1950);
    let solid = |app: &mut App| app.world().resource::<SubwayObstacles>().street.len();
    assert!(steps(&mut app, 2_000, |a| solid(a) > 300), "no station");
    let faces = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<(), With<crate::people::Face>>();
        q.iter(app.world()).count()
    };
    assert!(faces(&mut app) > 0, "expected elevated platform waiters");
    let cars = |app: &mut App| {
        let mut cars = app.world_mut().query::<(&Body, &Transform)>();
        let at = cars.iter(app.world()).map(|(_, t)| t.translation);
        at.collect::<Vec<_>>()
    };
    assert!(steps(&mut app, 4_000, |a| cars(a).len() > 5), "no train");
    let mut trains = app
        .world_mut()
        .query_filtered::<Has<Transform>, (With<ScatterAnchor>, With<Children>, Without<Mesh3d>)>();
    let placed: Vec<_> = trains.iter(app.world()).collect();
    assert!(
        !placed.is_empty() && placed.iter().all(|p| *p),
        "{placed:?}"
    );
    let before = cars(&mut app);
    steps(&mut app, 1, |_| true);
    assert_ne!(before, cars(&mut app));

    // From far off there is nothing left of either.
    app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(90_000., 25., 0.);
    steps(&mut app, 1, |_| true);
    assert_eq!(
        (solid(&mut app), cars(&mut app).len(), faces(&mut app)),
        (0, 0, 0)
    );
}

#[test]
fn an_arrow_stands_in_each_open_door_over_the_street() {
    use crate::landmarks::eyes::SubwayBeckons;
    use timefly_landmarks::beckon::Sign;
    let mut app = bronx(1950);
    // A train comes every few minutes.
    let step = std::time::Duration::from_secs(1);
    app.init_resource::<SubwayBeckons>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(step);
    let doors = |app: &mut App| {
        let all = &app.world().resource::<SubwayBeckons>().0;
        all.iter().filter(|(_, b)| b.sign == Sign::Door).count()
    };
    assert!(steps(&mut app, 4_000, |a| doors(a) > 1), "no open doors");
    assert!(steps(&mut app, 400, |a| doors(a) == 0), "they shut");
}

#[test]
fn there_are_none_before_the_table_begins() {
    let mut app = bronx(1910);
    assert!(!steps(&mut app, 40, |a| {
        !a.world().resource::<SubwayObstacles>().street.is_empty()
    }));
}

#[test]
fn a_train_opens_its_doors_to_the_platform() {
    let decks_year = CalendarYear(2026);
    for run in runs(decks_year) {
        for call in run.trip.legs.iter().flat_map(|l| l.calls()) {
            let Some(index) = call.station else {
                continue;
            };
            let hall = &stations()[index].halls[call.hall];
            let track = hall.tracks[call.track];
            let gaps = hall.platforms.iter().flatten().map(|e| (e - track).abs());
            let gap = gaps.fold(f64::INFINITY, f64::min) - run.stock.half_width_m();
            assert!(
                (-0.02..0.4).contains(&gap),
                "{} {gap}",
                stations()[index].name
            );
        }
    }
}
